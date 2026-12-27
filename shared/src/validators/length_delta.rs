use std::str;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Default, derive_more::Display, derive_more::FromStr)]
pub enum LengthMode {
    #[default]
    #[display("simple")]
    Simple,
    #[display("bytes")]
    Bytes,
    #[display("chars")]
    Chars,
}

pub fn length_delta(
    min: usize,
    max: usize,
    mode: &str,
) -> impl Fn(&field_delta::Delta<String>, &()) -> garde::Result {
    use garde::rules::length;

    move |value, _| {
        let Ok(mode) = mode.parse::<LengthMode>() else {
            let error = garde::Error::new("Invalid mode");
            return Err(error);
        };

        let Some(value) = value.value() else {
            // Unchanged or Clear is no validation
            return Ok(());
        };

        match mode {
            LengthMode::Simple => length::simple::apply(&value, (min, max)),
            LengthMode::Bytes => length::bytes::apply(&value, (min, max)),
            LengthMode::Chars => length::chars::apply(&value, (min, max)),
        }
    }
}
