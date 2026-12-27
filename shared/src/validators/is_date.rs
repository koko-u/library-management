pub const DATE_FORMAT: time::format_description::StaticFormatDescription =
    time::macros::format_description!("[year]-[month padding:none]-[day padding:none]");

pub fn is_date(value: &str, _: &()) -> garde::Result {
    let parsed = time::Date::parse(value, &DATE_FORMAT);
    if parsed.is_err() {
        let message = format!("field is not date format: {value}");
        return Err(garde::Error::new(message));
    }

    Ok(())
}

pub fn is_date_opt(value: &Option<String>, context: &()) -> garde::Result {
    let Some(value) = value.as_ref() else {
        return Ok(());
    };

    is_date(value, context)
}

pub fn is_date_delta(value: &field_delta::Delta<String>, context: &()) -> garde::Result {
    let Some(value) = value.value() else {
        return Ok(());
    };

    is_date(value, context)
}
