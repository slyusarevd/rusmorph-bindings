use js_sys::{Error, JSON, Reflect};
use rusmorph::{Cases, FioInput, Gender, SuggestOptions, WordVariant};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const RESULT_TYPES: &str = include_str!("results.d.ts");

fn js_error(error: rusmorph::Error) -> JsValue {
    let (kind, reason) = match &error {
        rusmorph::Error::Initialization(_) => ("Initialization", None),
        rusmorph::Error::Empty => ("Empty", None),
        rusmorph::Error::InvalidInput(_) => ("InvalidInput", None),
        rusmorph::Error::Limit(reason) => ("Limit", Some(format!("{reason:?}"))),
        _ => ("Error", None),
    };
    let result = Error::new(&error.to_string());
    result.set_name("RusmorphError");
    Reflect::set(&result, &"kind".into(), &kind.into()).unwrap();
    Reflect::set(
        &result,
        &"reason".into(),
        &reason.map_or(JsValue::NULL, JsValue::from),
    )
    .unwrap();
    result.into()
}

fn to_js(value: Value) -> Result<JsValue, JsValue> {
    JSON::parse(&value.to_string())
}

fn cases<T>(forms: &Cases<T>, encode: impl Fn(&T) -> Value) -> Value {
    json!({
        "nominative": encode(&forms.nominative),
        "genitive": encode(&forms.genitive),
        "dative": encode(&forms.dative),
        "accusative": encode(&forms.accusative),
        "instrumental": encode(&forms.instrumental),
        "prepositional": encode(&forms.prepositional),
    })
}

fn word_variant(variant: &WordVariant) -> Value {
    json!({
        "normalForm": variant.normal_form,
        "isKnown": variant.is_known,
        "forms": cases(&variant.forms, |word| json!(word)),
    })
}

#[wasm_bindgen]
pub struct MorphAnalyzer(rusmorph::MorphAnalyzer);

#[wasm_bindgen]
pub fn analyzer() -> Result<MorphAnalyzer, JsValue> {
    rusmorph::analyzer().map(MorphAnalyzer).map_err(js_error)
}

#[wasm_bindgen]
impl MorphAnalyzer {
    #[wasm_bindgen(js_name = normalForms)]
    pub fn normal_forms(&self, word: &str) -> Result<Vec<String>, JsValue> {
        self.0.normal_forms(word).map_err(js_error)
    }

    #[wasm_bindgen(js_name = wordIsKnown)]
    pub fn word_is_known(&self, word: &str) -> Result<bool, JsValue> {
        self.0.word_is_known(word).map_err(js_error)
    }

    #[wasm_bindgen(unchecked_return_type = "Reading[]")]
    pub fn parse(&self, word: &str) -> Result<JsValue, JsValue> {
        let readings = self.0.parse(word).map_err(js_error)?;
        let result: Vec<_> = readings
            .iter()
            .map(|reading| {
                json!({
                    "word": reading.word(),
                    "normalForm": reading.normal_form(),
                    "tag": reading.tag().as_str(),
                    "score": reading.score(),
                    "isKnown": reading.is_known(),
                })
            })
            .collect();
        to_js(Value::Array(result))
    }

    #[wasm_bindgen(js_name = agreeWithNumber, unchecked_return_type = "(string | null)[]")]
    pub fn agree_with_number(&self, word: &str, number: f64) -> Result<JsValue, JsValue> {
        if !js_sys::Number::is_safe_integer(&number.into()) || number < 0.0 {
            return Err(js_error(rusmorph::Error::InvalidInput(
                "ожидается целое неотрицательное число в пределах точности JavaScript".into(),
            )));
        }
        let readings = self.0.parse(word).map_err(js_error)?;
        let forms = readings
            .iter()
            .map(|reading| {
                reading
                    .make_agree_with_number(number as u64)
                    .map(|form| form.map(|form| form.word().to_owned()))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(js_error)?;
        to_js(json!(forms))
    }

    #[wasm_bindgen(js_name = inflectWord, unchecked_return_type = "WordForms")]
    pub fn inflect_word(&self, word: &str) -> Result<JsValue, JsValue> {
        let forms = self.0.inflect_word(word).map_err(js_error)?;
        let result = json!({
            "singular": forms.singular.iter().map(word_variant).collect::<Vec<_>>(),
            "plural": forms.plural.iter().map(word_variant).collect::<Vec<_>>(),
        });
        to_js(result)
    }

    #[wasm_bindgen(js_name = inflectFio, unchecked_return_type = "FioForms")]
    pub fn inflect_fio(
        &self,
        text: &str,
        #[wasm_bindgen(unchecked_optional_param_type = "Gender | null")] gender: Option<String>,
    ) -> Result<JsValue, JsValue> {
        let gender = match gender.as_deref().unwrap_or("unknown") {
            "unknown" => Gender::Unknown,
            "male" => Gender::Male,
            "female" => Gender::Female,
            other => {
                return Err(js_error(rusmorph::Error::InvalidInput(format!(
                    "неизвестный пол: {other}"
                ))));
            }
        };
        let fio = self
            .0
            .inflect_fio(FioInput::from(text).with_gender(gender))
            .map_err(js_error)?;
        let result = json!({
            "gender": fio.gender.as_str(),
            "parts": fio.parts.iter().map(|part| json!({
                "kind": format!("{:?}", part.kind),
                "text": part.text,
            })).collect::<Vec<_>>(),
            "forms": cases(&fio.forms, |form| json!({
                "value": form.value,
                "notices": form.notices.iter().map(|notice| json!({
                    "kind": notice.kind.code(), "message": notice.kind.message(),
                    "fragment": notice.fragment, "alternatives": notice.alternatives,
                })).collect::<Vec<_>>(),
            })),
        });
        to_js(result)
    }

    pub fn suggest(
        &self,
        word: &str,
        #[wasm_bindgen(js_name = maxDistance)] max_distance: Option<f64>,
        limit: Option<f64>,
    ) -> Result<Vec<String>, JsValue> {
        let mut options = SuggestOptions::default();
        options.max_distance = max_distance.map(nonnegative_integer).transpose()?;
        options.limit = limit.map(nonnegative_integer).transpose()?;
        self.0.suggest_with_options(word, options).map_err(js_error)
    }
}

fn nonnegative_integer(value: f64) -> Result<usize, JsValue> {
    if value.fract() == 0.0 && (0.0..=usize::MAX as f64).contains(&value) {
        Ok(value as usize)
    } else {
        Err(js_error(rusmorph::Error::InvalidInput(
            "ожидается целое неотрицательное число".into(),
        )))
    }
}
