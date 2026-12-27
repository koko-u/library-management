pub fn is_url_delta(value: &field_delta::Delta<String>, _context: &()) -> garde::Result {
    let Some(value) = value.value() else {
        return Ok(());
    };

    let prased = value.parse::<url::Url>();
    if prased.is_err() {
        let message = format!("field is not valid url: {value}");
        return Err(garde::Error::new(message));
    }

    Ok(())
}
