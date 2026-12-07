use validator::{ValidationError, ValidationErrors};

pub fn field_label(field: &str) -> String {
    match field {
        "name" => "Nama".to_string(),
        "email" => "Email".to_string(),
        "password" => "Password".to_string(),
        "phone" => "Phone".to_string(),
        _ => field.to_string(),
    }
}

pub fn validation_error_message(field: &str, error: &ValidationError) -> String {
    let label = field_label(field);
    match error.code.as_ref() {
        "length" => {
            if let Some(min) = error.params.get("min").and_then(|v| v.as_u64()) {
                format!("{label} minimal {min} karakter")
            } else if let Some(max) = error.params.get("max").and_then(|v| v.as_u64()) {
                format!("{label} maksimal {max} karakter")
            } else if let Some(equal) = error.params.get("equal").and_then(|v| v.as_u64()) {
                format!("{label} harus berisi {equal} karakter")
            } else {
                format!("{label} panjang tidak valid")
            }
        }
        "email" => format!("{label} harus berupa email yang valid"),
        "url" => format!("{label} harus berupa url yang valid"),
        "regex" => {
            if field == "phone" {
                format!("{label} harus berupa nomor telepon yang valid")
            } else {
                format!("{label} harus berupa format yang valid")
            }
        }
        _ => format!("{label} tidak valid"),
    }
}

pub fn validation_errors_to_message(err: &ValidationErrors) -> String {
    let mut messages: Vec<String> = Vec::new();
    for (field, field_errors) in err.field_errors() {
        for error in field_errors {
            messages.push(validation_error_message(field, error));
        }
    }
    messages.join(", ")
}

   