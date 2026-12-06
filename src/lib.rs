mod data;

use rusmorph::{Case, Error, FioParse, Grammeme, MorphAnalyzer, Parse, SuggestOptions};
use serde_json::json;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::{Mutex, OnceLock};

static ANALYZER: OnceLock<Result<MorphAnalyzer, String>> = OnceLock::new();

struct RmAnalyzer {
    analyzer: &'static MorphAnalyzer,
}
struct RmReadings {
    readings: Mutex<Vec<Parse<'static>>>,
}
struct RmFio(FioParse<'static>);

fn core_error(error: Error) -> String {
    let kind = match &error {
        Error::Initialization(_) => "Initialization",
        Error::Empty => "Empty",
        Error::InvalidInput(_) => "InvalidInput",
        Error::Limit(reason) => return format!("Limit.{reason:?}\n{error}"),
        _ => "Error",
    };
    format!("{kind}\n{error}")
}

impl RmAnalyzer {
    fn shared() -> Result<Self, String> {
        match ANALYZER.get_or_init(|| rusmorph::analyzer().map_err(core_error)) {
            Ok(analyzer) => Ok(Self { analyzer }),
            Err(message) => Err(message.clone()),
        }
    }
}

impl RmReadings {
    fn store(readings: Vec<Parse<'static>>, count: &mut usize) -> *mut Self {
        *count = readings.len();
        Box::into_raw(Box::new(Self {
            readings: Mutex::new(readings),
        }))
    }

    fn with_reading<T>(
        &self,
        index: usize,
        operation: impl FnOnce(&Parse<'static>) -> Result<T, String>,
    ) -> Result<T, String> {
        let readings = self
            .readings
            .lock()
            .map_err(|_| "результаты разбора недоступны после критической ошибки")?;
        let reading = readings.get(index).ok_or("индекс разбора вне диапазона")?;
        operation(reading)
    }
}

fn exported_string(text: &str) -> Result<*mut c_char, String> {
    CString::new(text).map(CString::into_raw).map_err(|error| {
        format!(
            "нулевой байт в выходной строке на позиции {}",
            error.nul_position()
        )
    })
}

unsafe fn read_utf8<'a>(pointer: *const c_char) -> Result<&'a str, String> {
    if pointer.is_null() {
        return Err("передан нулевой указатель на строку".into());
    }
    unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .map_err(|error| format!("некорректный UTF-8: ошибка с байта {}", error.valid_up_to()))
}

unsafe fn call<T: Default>(
    error: *mut *mut c_char,
    operation: impl FnOnce() -> Result<T, String>,
) -> T {
    if error.is_null() {
        return T::default();
    }
    unsafe { error.write(ptr::null_mut()) };
    match catch_unwind(AssertUnwindSafe(operation))
        .unwrap_or_else(|_| Err("критическая ошибка rusmorph при выполнении операции".into()))
    {
        Ok(value) => value,
        Err(message) => {
            let message = CString::new(message.replace('\0', " "))
                .expect("после замены в сообщении остался нулевой символ");
            unsafe { error.write(message.into_raw()) };
            T::default()
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_analyzer_new(error: *mut *mut c_char) -> *mut RmAnalyzer {
    unsafe { call(error, || Ok(Box::into_raw(Box::new(RmAnalyzer::shared()?)))) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_analyzer_free(handle: *mut RmAnalyzer) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_parse(
    handle: &RmAnalyzer,
    word: *const c_char,
    count: &mut usize,
    error: *mut *mut c_char,
) -> *mut RmReadings {
    unsafe {
        call(error, || {
            let readings = handle
                .analyzer
                .parse(read_utf8(word)?)
                .map_err(core_error)?;
            Ok(RmReadings::store(readings, count))
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_readings_free(handle: *mut RmReadings) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_string_free(text: *mut c_char) {
    if !text.is_null() {
        drop(unsafe { CString::from_raw(text) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_reading(
    handle: &RmReadings,
    index: usize,
    attribute: *const c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    unsafe {
        call(error, || {
            handle.with_reading(index, |reading| match read_utf8(attribute)? {
                "word" => exported_string(reading.word()),
                "normal_form" => exported_string(reading.normal_form()),
                "score" => exported_string(&reading.score().to_string()),
                "method" => exported_string(&format!("{:?}", reading.method())),
                "is_known" => exported_string(if reading.is_known() { "1" } else { "0" }),
                "tag" => exported_string(&data::tag(reading.tag()).to_string()),
                _ => Err("неизвестный метод Parse".into()),
            })
        })
    }
}

fn derive_readings<'a>(
    reading: &Parse<'a>,
    operation: &str,
    argument: &str,
) -> Result<Vec<Parse<'a>>, String> {
    match operation {
        "normalized" => Ok(vec![reading.normalized().map_err(core_error)?]),
        "lexeme" => reading.lexeme().map_err(core_error),
        "make_agree_with_number" => {
            let number = argument
                .parse()
                .map_err(|_| "ожидается целое число от 0 до 18446744073709551615")?;
            let form = reading.make_agree_with_number(number).map_err(core_error)?;
            Ok(form.into_iter().collect())
        }
        "inflect" => {
            let grammemes = argument
                .split_ascii_whitespace()
                .map(|code| {
                    Grammeme::from_name(code)
                        .ok_or_else(|| format!("неизвестный код граммемы: {code}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let form = reading.inflect(&grammemes).map_err(core_error)?;
            Ok(form.into_iter().collect())
        }
        _ => Err("неизвестный метод Parse".into()),
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_derive(
    handle: &RmReadings,
    index: usize,
    operation: *const c_char,
    argument: *const c_char,
    count: &mut usize,
    error: *mut *mut c_char,
) -> *mut RmReadings {
    unsafe {
        call(error, || {
            let operation = read_utf8(operation)?;
            let argument = read_utf8(argument)?;
            let derived = handle.with_reading(index, |reading| {
                derive_readings(reading, operation, argument)
            })?;
            Ok(RmReadings::store(derived, count))
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_word_is_known(
    handle: &RmAnalyzer,
    word: *const c_char,
    error: *mut *mut c_char,
) -> bool {
    unsafe {
        call(error, || {
            handle
                .analyzer
                .word_is_known(read_utf8(word)?)
                .map_err(core_error)
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_words(
    handle: &RmAnalyzer,
    operation: *const c_char,
    word: *const c_char,
    options: *const c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    unsafe {
        call(error, || {
            let word = read_utf8(word)?;
            let result = match read_utf8(operation)? {
                "normal_forms" => json!(handle.analyzer.normal_forms(word).map_err(core_error)?),
                "suggest" => json!(handle.analyzer.suggest(word).map_err(core_error)?),
                "suggest_with_options" => {
                    let (max_distance, limit): (Option<usize>, Option<usize>) =
                        serde_json::from_str(read_utf8(options)?)
                            .map_err(|error| format!("некорректные параметры поиска: ожидается пара неотрицательных целых чисел или null (строка {}, столбец {})", error.line(), error.column()))?;
                    let mut options = SuggestOptions::default();
                    options.max_distance = max_distance;
                    options.limit = limit;
                    json!(
                        handle
                            .analyzer
                            .suggest_with_options(word, options)
                            .map_err(core_error)?
                    )
                }
                "inflect_word" => {
                    let forms = handle.analyzer.inflect_word(word).map_err(core_error)?;
                    json!([
                        data::word_variants(&forms.singular),
                        data::word_variants(&forms.plural)
                    ])
                }
                _ => return Err("неизвестный метод анализатора".into()),
            };
            exported_string(&result.to_string())
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_parse_fio(
    handle: &RmAnalyzer,
    source: *const c_char,
    gender: *const c_char,
    error: *mut *mut c_char,
) -> *mut RmFio {
    unsafe {
        call(error, || {
            let result = data::with_fio_input(read_utf8(source)?, read_utf8(gender)?, |input| {
                handle.analyzer.parse_fio(input).map_err(core_error)
            })?;
            Ok(Box::into_raw(Box::new(RmFio(result))))
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_fio_free(handle: *mut RmFio) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_fio(
    handle: &RmFio,
    operation: *const c_char,
    argument: *const c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    unsafe {
        call(error, || {
            let fio = &handle.0;
            let result = match read_utf8(operation)? {
                "parts" => json!(fio.parts().iter().map(data::part).collect::<Vec<_>>()),
                "gender" => json!(fio.gender().as_str()),
                "notices" => json!(fio.notices().iter().map(data::notice).collect::<Vec<_>>()),
                "inflect" => data::fio_form(
                    &fio.inflect(read_utf8(argument)?.parse::<Case>().map_err(core_error)?)
                        .map_err(core_error)?,
                ),
                "all_cases" => data::fio_forms(&fio.all_cases().map_err(core_error)?),
                _ => return Err("неизвестный метод FioParse".into()),
            };
            exported_string(&result.to_string())
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_grammemes(error: *mut *mut c_char) -> *mut c_char {
    unsafe {
        call(error, || {
            let rows: Vec<_> = Grammeme::ALL
                .iter()
                .map(|grammeme| {
                    let category = grammeme.category().map(|category| format!("{category:?}"));
                    (format!("{grammeme:?}"), grammeme.name(), category)
                })
                .collect();
            exported_string(&json!(rows).to_string())
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_inflect_fio(
    handle: &RmAnalyzer,
    source: *const c_char,
    gender: *const c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    unsafe {
        call(error, || {
            let forms = data::with_fio_input(read_utf8(source)?, read_utf8(gender)?, |input| {
                handle.analyzer.inflect_fio(input).map_err(core_error)
            })?;
            exported_string(&data::fio_forms(&forms).to_string())
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rm_notice_kinds(error: *mut *mut c_char) -> *mut c_char {
    use rusmorph::NoticeKind::*;
    let kinds = [
        WordUnchanged,
        HeuristicEnding,
        GenderUnknown,
        GenderHintConflict,
        GenderMismatch,
        LayoutGuessed,
    ];
    unsafe {
        call(error, || {
            exported_string(
                &json!(kinds.map(|kind| (format!("{kind:?}"), kind.code(), kind.message())))
                    .to_string(),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::thread;

    #[test]
    fn invalid_c_strings_report_the_byte_offset() {
        let input = [0xd0u8, 0xaf, 0xff, 0];
        let error = unsafe { read_utf8(input.as_ptr().cast()) }.unwrap_err();
        assert_eq!(error, "некорректный UTF-8: ошибка с байта 2");
        assert_eq!(
            exported_string("Я\0").unwrap_err(),
            "нулевой байт в выходной строке на позиции 2"
        );
    }

    #[test]
    fn concurrent_handles_share_the_analyzer() {
        fn require_send_sync<T: Send + Sync>() {}
        require_send_sync::<RmReadings>();
        require_send_sync::<RmFio>();

        const WORKER_COUNT: usize = 8;
        let barrier = Barrier::new(WORKER_COUNT);
        thread::scope(|scope| {
            let workers: Vec<_> = (0..WORKER_COUNT)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        RmAnalyzer::shared().unwrap().analyzer
                    })
                })
                .collect();
            let mut analyzers = workers.into_iter().map(|worker| worker.join().unwrap());
            let first = analyzers.next().unwrap();
            assert!(analyzers.all(|analyzer| ptr::eq(first, analyzer)));
        });
    }
}
