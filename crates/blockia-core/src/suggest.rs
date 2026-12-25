//! Persian/English name -> registry id suggestions (docs/03, stage 06 helper).

fn transliterate_char(c: char) -> &'static str {
    match c {
        'آ' | 'ا' | 'أ' | 'إ' | 'ٱ' => "a",
        'ب' => "b",
        'پ' => "p",
        'ت' | 'ط' => "t",
        'ث' | 'س' | 'ص' => "s",
        'ج' => "j",
        'چ' => "ch",
        'ح' | 'ه' | 'ة' => "h",
        'خ' => "kh",
        'د' => "d",
        'ذ' | 'ز' | 'ض' | 'ظ' => "z",
        'ر' => "r",
        'ژ' => "zh",
        'ش' => "sh",
        'ع' | 'غ' => "a",
        'ف' => "f",
        'ق' => "gh",
        'ک' | 'ك' => "k",
        'گ' => "g",
        'ل' => "l",
        'م' => "m",
        'ن' => "n",
        'و' | 'ؤ' => "v",
        'ی' | 'ي' | 'ى' => "y",
        'ء' => "",
        '۰' => "0",
        '۱' => "1",
        '۲' => "2",
        '۳' => "3",
        '۴' => "4",
        '۵' => "5",
        '۶' => "6",
        '۷' => "7",
        '۸' => "8",
        '۹' => "9",
        _ => "",
    }
}

pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if let Some(rep) = match ch {
            '\u{200c}' | '\u{200f}' | '\u{200e}' => Some(""),
            ' ' | '\t' | '-' | '_' | '.' | '/' | '\\' => Some("_"),
            _ => {
                let t = transliterate_char(ch);
                if t.is_empty() { None } else { Some(t) }
            }
        } {
            out.push_str(rep);
        }
    }
    let mut collapsed = String::new();
    let mut last_underscore = false;
    for ch in out.chars() {
        if ch == '_' {
            if !last_underscore && !collapsed.is_empty() {
                collapsed.push('_');
            }
            last_underscore = true;
        } else {
            collapsed.push(ch);
            last_underscore = false;
        }
    }
    let trimmed = collapsed.trim_matches('_').to_string();
    let mut slug = if trimmed.is_empty() {
        "new_object".to_string()
    } else {
        trimmed
    };
    if slug.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        slug = format!("obj_{slug}");
    }
    slug.truncate(32);
    slug.trim_end_matches('_').to_string()
}

pub fn suggest_registry_id(mod_id: &str, kind: &str, name: &str) -> (String, String) {
    let slug = slugify(name);
    let path = match kind {
        "texture" => {
            if name.trim().is_empty() {
                "item/new_texture".to_string()
            } else if slug.starts_with("block") || slug.starts_with("item") {
                slug
            } else {
                format!("item/{slug}")
            }
        }
        _ => slug,
    };
    let id = format!("{mod_id}:{path}");
    let reason_fa = if id.ends_with(":new_object") || id.ends_with("/new_texture") {
        "اسمت رو بنویس تا شناسه رو خودم پیشنهاد بدم.".to_string()
    } else {
        "شناسه از روی اسمت درست شد؛ لازم نیست انگلیسی بلد باشی، می‌تونی عوضش کنی.".to_string()
    };
    (id, reason_fa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transliterates_persian_and_keeps_ascii() {
        assert_eq!(slugify("خردهٔ اخگر"), "khrdh_akhgr");
        assert_eq!(slugify("Ember Shard"), "ember_shard");
        assert_eq!(slugify("۱۲۳"), "obj_123");
        assert_eq!(slugify("   "), "new_object");
        assert_eq!(
            suggest_registry_id("firecraft", "item", "شمشیر آتش").0,
            "firecraft:shmshyr_atsh"
        );
    }
}
