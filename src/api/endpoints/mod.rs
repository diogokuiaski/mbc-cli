pub mod orderbook;
pub mod ticker;
pub mod trades;

use crate::error::{MbcError, Result};

pub(super) fn normalize_symbol(symbol: &str) -> Result<String> {
    let mut parts = symbol.trim().split('-');
    let base = parts.next().unwrap_or_default();
    let quote = parts.next().unwrap_or_default();

    if base.is_empty()
        || quote.is_empty()
        || parts.next().is_some()
        || [base, quote].iter().any(|part| {
            !part
                .chars()
                .all(|character| character.is_ascii_alphanumeric())
        })
    {
        return Err(MbcError::InvalidData(
            "Market symbol must use BASE-QUOTE format (for example, BTC-BRL)".to_string(),
        ));
    }

    Ok(format!(
        "{}-{}",
        base.to_ascii_uppercase(),
        quote.to_ascii_uppercase()
    ))
}

#[cfg(test)]
mod tests {
    use super::normalize_symbol;

    #[test]
    fn market_symbols_require_base_quote_format() {
        assert_eq!(normalize_symbol("btc-brl").unwrap(), "BTC-BRL");
        assert!(normalize_symbol("BTC").is_err());
    }
}
