use serde_json::Value;
type Layout = serde_json::Map<String, Value>;
pub(super) fn outputs(report: &Value) -> Result<&Layout, String> {
    let entries = report["outputs"]
        .as_object()
        .ok_or("Inventaris tidak valid")?;
    for item in entries.values() {
        if item["active"] == false {
            continue;
        }
        if item["active"] != true
            || !["width", "height", "refresh"]
                .iter()
                .all(|k| item["mode"][k].as_u64().is_some_and(|n| n > 0))
            || !item["scale"].as_f64().is_some_and(|n| n > 0.0)
            || !item["transform"].is_string()
        {
            return Err("Data mode tidak lengkap".into());
        }
        rect(item)?;
    }
    Ok(entries)
}
fn rect(item: &Value) -> Result<[i64; 4], String> {
    let mut result = [0; 4];
    for (i, key) in ["x", "y", "width", "height"].iter().enumerate() {
        result[i] = item["rect"][key]
            .as_i64()
            .filter(|v| i32::try_from(*v).is_ok())
            .ok_or("Koordinat tidak valid")?;
    }
    if result[2] <= 0 || result[3] <= 0 {
        return Err("Ukuran tidak valid".into());
    }
    Ok(result)
}
pub fn audit(before: &Value, during: &Value, after: Option<&Value>) -> Result<String, String> {
    let initial = outputs(before)?;
    let live = outputs(during)?;
    if !initial.values().any(|o| o["active"] == true)
        || live.len() != initial.len() + 1
        || !initial.iter().all(|(k, v)| live.get(k) == Some(v))
    {
        return Err("Inventaris awal berubah atau jumlah tambahan salah".into());
    }
    let (name, new) = live
        .iter()
        .find(|(k, _)| !initial.contains_key(*k))
        .ok_or("Output baru tidak ditemukan")?;
    if !name
        .strip_prefix("HEADLESS-")
        .is_some_and(|n| n.parse::<u32>().is_ok())
        || new["active"] != true
        || new["mode"]["width"] != 1280
        || new["mode"]["height"] != 720
    {
        return Err("Identitas atau mode output uji tidak sesuai".into());
    }
    let [x, y, w, h] = rect(new)?;
    for item in initial.values().filter(|o| o["active"] == true) {
        let [a, b, c, d] = rect(item)?;
        if x < a + c && a < x + w && y < b + d && b < y + h {
            return Err("Output bertumpuk".into());
        }
    }
    if let Some(report) = after {
        let mut restored = outputs(report)?.clone();
        if restored.remove(name).is_some_and(|o| o["active"] != false) || &restored != initial {
            return Err("Layout belum pulih".into());
        }
    }
    Ok(name.clone())
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn sample() -> (Value, Value) {
        let base = json!({"active":true,"rect":{"x":0,"y":0,"width":1920,"height":1080},"mode":{"width":1920,"height":1080,"refresh":60000},"scale":1,"transform":"normal"});
        let before = json!({"outputs":{"eDP-1":base}});
        let mut during = before.clone();
        during["outputs"]["HEADLESS-2"] = json!({"active":true,"rect":{"x":1920,"y":0,"width":1280,"height":720},"mode":{"width":1280,"height":720,"refresh":60000},"scale":1,"transform":"normal"});
        (before, during)
    }
    #[test]
    fn reject_incomplete_physical_inventory() {
        let (mut a, mut b) = sample();
        for report in [&mut a, &mut b] {
            report["outputs"]["eDP-1"]["mode"] = Value::Null;
        }
        assert!(audit(&a, &b, None).is_err());
    }
    #[test]
    fn extend_and_recover() {
        let (a, b) = sample();
        assert_eq!(audit(&a, &b, None).unwrap(), "HEADLESS-2");
        assert!(audit(&a, &b, Some(&a)).is_ok());
        let mut off = b.clone();
        off["outputs"]["HEADLESS-2"]["active"] = json!(false);
        assert!(audit(&a, &b, Some(&off)).is_ok());
        assert!(audit(&a, &b, Some(&b)).is_err());
    }
    #[test]
    fn reject_ambiguous_or_changed_layout() {
        let (a, b) = sample();
        for (key, val) in [
            ("eDP-1", json!(null)),
            ("HEADLESS-3", json!({})),
            ("HEADLESS-2", json!({})),
        ] {
            let mut changed = b.clone();
            changed["outputs"][key] = val;
            assert!(audit(&a, &changed, None).is_err());
        }
        let mut moved = b.clone();
        moved["outputs"]["eDP-1"]["rect"]["x"] = json!(1);
        assert!(audit(&a, &moved, None).is_err());
        assert!(audit(&a, &b, Some(&moved)).is_err());
        assert!(audit(&a, &a, None).is_err());
        let mut overlap = b.clone();
        overlap["outputs"]["HEADLESS-2"]["rect"]["x"] = json!(0);
        assert!(audit(&a, &overlap, None).is_err());
    }
}
