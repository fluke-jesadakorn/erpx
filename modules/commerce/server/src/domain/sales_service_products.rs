//! Pure domain for the native Commerce Sales service-product catalogue.
//! Strict successor of TS `salesServiceProductSchema` (productSchema with
//! `itemType=service`, `trackingMode=none` default, `expectedVersion` banned).
use erpx_platform_shared_server::public::BusinessError;
use serde_json::Value;

pub const CREATE_OPERATION: &str = "commerce.products.create";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalesServiceProductInput {
    pub sku: String,
    pub name: String,
    pub unit: String,
    pub price_minor: i64,
    pub tax_bps: i64,
    pub status: String,
}

pub fn invalid() -> BusinessError {
    BusinessError::invalid(
        "COMMERCE_SALES_SERVICE_PRODUCT_INVALID",
        "Use a valid service product.",
    )
}

pub fn changed() -> BusinessError {
    BusinessError::new(
        erpx_platform_shared_server::public::FailureKind::Conflict,
        "SALES_SERVICE_PRODUCT_SOURCE_CHANGED",
        "The original Sales posting, product or price source changed before completion.",
    )
}

fn text(raw: &Value, field: &str, min: usize, max: usize) -> Result<String, BusinessError> {
    let v = raw.get(field).and_then(Value::as_str).ok_or_else(invalid)?;
    let t = v.trim();
    if t.len() < min || t.len() > max || t.chars().any(char::is_control) {
        return Err(invalid());
    }
    Ok(t.to_owned())
}

/// TS `amount` is `^\d+(\.\d{1,2})?$`; minor units are x100.
pub fn decimal_to_minor(raw: &str) -> Result<i64, BusinessError> {
    let (whole, frac) = match raw.split_once('.') {
        Some((w, f)) => (w, f),
        None => (raw, ""),
    };
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || frac.len() > 2
        || !frac.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid());
    }
    let whole: i64 = whole.parse().map_err(|_| invalid())?;
    let frac: i64 = if frac.is_empty() {
        0
    } else {
        format!("{frac:0<2}").parse().map_err(|_| invalid())?
    };
    whole.checked_mul(100).and_then(|v| v.checked_add(frac)).ok_or_else(invalid)
}

pub fn parse(raw: &Value) -> Result<SalesServiceProductInput, BusinessError> {
    let obj = raw.as_object().ok_or_else(invalid)?;
    const ALLOWED: &[&str] = &[
        "itemType", "trackingMode", "sku", "name", "unit", "price", "taxBps", "status",
    ];
    if obj.keys().any(|k| !ALLOWED.contains(&k.as_str())) {
        return Err(invalid());
    }
    if raw.get("itemType").and_then(Value::as_str) != Some("service") {
        return Err(invalid());
    }
    match raw.get("trackingMode") {
        None => {}
        Some(Value::String(s)) if s == "none" => {}
        _ => return Err(invalid()),
    }
    let status = match raw.get("status") {
        None | Some(Value::Null) => "active".to_owned(),
        Some(Value::String(s)) if s == "active" || s == "archived" => s.clone(),
        _ => return Err(invalid()),
    };
    let tax_bps = match raw.get("taxBps") {
        None | Some(Value::Null) => 0,
        Some(Value::Number(n)) => n.as_i64().filter(|v| (0..=10000).contains(v)).ok_or_else(invalid)?,
        _ => return Err(invalid()),
    };
    let unit = match raw.get("unit") {
        None | Some(Value::Null) => "each".to_owned(),
        _ => text(raw, "unit", 1, 30)?,
    };
    Ok(SalesServiceProductInput {
        sku: text(raw, "sku", 2, 40)?,
        name: text(raw, "name", 2, 160)?,
        unit,
        price_minor: decimal_to_minor(raw.get("price").and_then(Value::as_str).ok_or_else(invalid)?)?,
        tax_bps,
        status,
    })
}

/// TS record id for a create: `products-${key}`.
pub fn product_id(key: &str) -> String {
    format!("products-{key}")
}

/// TS `matches()` against the `commerce_products` source image.
pub fn matches_image(
    image: &Value,
    company_id: &str,
    input: &SalesServiceProductInput,
    id: &str,
) -> bool {
    image.get("id").and_then(Value::as_str) == Some(id)
        && image.get("company_id").and_then(Value::as_str) == Some(company_id)
        && image.get("version").and_then(Value::as_i64) == Some(1)
        && image.get("item_type").and_then(Value::as_str) == Some("service")
        && image.get("tracking_mode").and_then(Value::as_str) == Some("none")
        && image.get("sku").and_then(Value::as_str) == Some(input.sku.as_str())
        && image.get("name").and_then(Value::as_str) == Some(input.name.as_str())
        && image.get("unit").and_then(Value::as_str) == Some(input.unit.as_str())
        && image.get("status").and_then(Value::as_str) == Some(input.status.as_str())
        && image.get("price_minor").and_then(Value::as_i64) == Some(input.price_minor)
        && image.get("tax_bps").and_then(Value::as_i64) == Some(input.tax_bps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn raw() -> Value {
        json!({"itemType":"service","sku":" SVC-1 ","name":"Support","price":"12.3","taxBps":700})
    }

    #[test]
    fn parses_defaults_and_minor() {
        let v = parse(&raw()).unwrap();
        assert_eq!(v.sku, "SVC-1");
        assert_eq!(v.unit, "each");
        assert_eq!(v.status, "active");
        assert_eq!(v.price_minor, 1230);
        assert_eq!(product_id("k1"), "products-k1");
    }

    #[test]
    fn rejects_non_service_tracking_and_expected_version() {
        let mut v = raw();
        v["itemType"] = json!("stock");
        assert!(parse(&v).is_err());
        let mut v = raw();
        v["trackingMode"] = json!("lot");
        assert!(parse(&v).is_err());
        let mut v = raw();
        v["expectedVersion"] = json!(1);
        assert!(parse(&v).is_err());
        let mut v = raw();
        v["price"] = json!("1.234");
        assert!(parse(&v).is_err());
    }

    #[test]
    fn matches_image_exact() {
        let v = parse(&raw()).unwrap();
        let image = json!({"id":"products-k1","company_id":"c","version":1,"item_type":"service","tracking_mode":"none","sku":"SVC-1","name":"Support","unit":"each","status":"active","price_minor":1230,"tax_bps":700});
        assert!(matches_image(&image, "c", &v, "products-k1"));
        assert!(!matches_image(&image, "c", &v, "products-other"));
    }
}
