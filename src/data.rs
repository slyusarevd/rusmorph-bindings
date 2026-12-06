use rusmorph::{
    Case, Cases, FioForm, FioForms, FioInput, Gender, Grammeme, Notice, Part, PartKind, Tag,
    WordVariant,
};
use serde_json::{Value, json};

fn cases<T>(forms: &Cases<T>, encode: impl Fn(&T) -> Value) -> Value {
    Value::Array(
        Case::ALL
            .iter()
            .map(|&case| encode(forms.get(case)))
            .collect(),
    )
}

fn word_variant(variant: &WordVariant) -> Value {
    json!([
        variant.normal_form,
        cases(&variant.forms, |word| json!(word)),
        variant.is_known
    ])
}

pub(crate) fn word_variants(variants: &[WordVariant]) -> Vec<Value> {
    variants.iter().map(word_variant).collect()
}

pub(crate) fn notice(notice: &Notice) -> Value {
    json!([
        [notice.kind.code(), notice.kind.message()],
        notice.fragment,
        notice.alternatives
    ])
}

pub(crate) fn part(part: &Part) -> Value {
    json!([format!("{:?}", part.kind), part.text])
}

pub(crate) fn fio_form(form: &FioForm) -> Value {
    json!([
        form.value,
        form.notices.iter().map(notice).collect::<Vec<_>>()
    ])
}

pub(crate) fn fio_forms(result: &FioForms) -> Value {
    json!([
        cases(&result.forms, fio_form),
        result.gender.as_str(),
        result.parts.iter().map(part).collect::<Vec<_>>()
    ])
}

pub(crate) fn tag(tag: &Tag) -> Value {
    let features = [
        tag.pos(),
        tag.gender(),
        tag.grammatical_number(),
        tag.case(),
        tag.person(),
        tag.tense(),
    ]
    .map(|feature| feature.map(Grammeme::name));
    let grammemes: Vec<_> = tag.grammemes().iter().map(Grammeme::name).collect();
    json!([tag.as_str(), grammemes, features])
}

fn parse_part(row: &Value) -> Result<Part, &'static str> {
    let mut fields = row.as_array().ok_or("неизвестная роль части ФИО")?.iter();
    let kind = match fields.next().and_then(Value::as_str) {
        Some("Surname") => PartKind::Surname,
        Some("FirstName") => PartKind::FirstName,
        Some("Patronymic") => PartKind::Patronymic,
        _ => return Err("неизвестная роль части ФИО"),
    };
    let text = fields
        .next()
        .and_then(Value::as_str)
        .ok_or("ожидается текст части ФИО")?;
    Ok(Part::new(kind, text))
}

pub(crate) fn with_fio_input<T>(
    source_json: &str,
    gender: &str,
    analyze: impl FnOnce(FioInput<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let source: Value = serde_json::from_str(source_json).map_err(|error| {
        format!(
            "некорректный JSON для ФИО (строка {}, столбец {})",
            error.line(),
            error.column()
        )
    })?;
    let gender = match gender {
        "unknown" => Gender::Unknown,
        "male" => Gender::Male,
        "female" => Gender::Female,
        _ => return Err(format!("InvalidInput\nнеизвестный пол: {gender}")),
    };
    if let Some(text) = source.as_str() {
        return analyze(FioInput::from(text).with_gender(gender));
    }
    let rows = source
        .as_array()
        .ok_or("ожидается строка или список частей ФИО")?;
    let parts = rows.iter().map(parse_part).collect::<Result<Vec<_>, _>>()?;
    analyze(FioInput::parts(&parts).with_gender(gender))
}
