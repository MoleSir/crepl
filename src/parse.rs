use std::ffi::CString;

#[derive(Debug, Clone)]
pub enum Value {
    Int(i32),            // 800, 0xFF0000FF
    String(CString),     // "Bajoding"
} 

// InitWindow 800 600 "Bajoding" => (InitWindow, [Value(800), Value(600), Value("Bajoding")])
pub fn parse_function_call(input: &str) -> anyhow::Result<(&str, Vec<Value>)> {
    let parts: Vec<_> = input.trim().split_whitespace().collect();

    match parts.len() {
        0 => Err(anyhow::anyhow!("empty input!")),
        1 => Ok((parts[0], vec![])),
        _ => {
            let func_name = parts[0];
            let args = parts.into_iter()
                .skip(1)
                .map(|part| parse_value(part) )
                .collect::<anyhow::Result<Vec<Value>>>()?;

            Ok((func_name, args))
        }
    }
}

fn parse_value(input: &str) -> anyhow::Result<Value> {
    let input = input.trim();

    if input.starts_with("0x") || input.starts_with("0X") {
        let hex_str = &input[2..];
        if let Ok(value) = u32::from_str_radix(hex_str, 16) {
            return Ok(Value::Int(value as i32));
        }
    }

    if let Ok(value) = input.parse::<i32>() {
        return Ok(Value::Int(value));
    } 

    if input.starts_with('"') && input.ends_with('"') && input.len() >= 2 {
        let inner = &input[1..input.len() - 1];
        return Ok(Value::String(CString::new(inner.to_string())?))
    }

    Err(anyhow::anyhow!("invalid input value: {input}"))
}