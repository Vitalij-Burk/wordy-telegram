use teloxide::utils::command::ParseError;

pub fn parse_to_translate_data(data: String) -> Result<(String, String, String), ParseError> {
    let split = data.split(" ");
    let mut words = split.collect::<Vec<&str>>();
    let source_language = words[words.len() - 1].trim().to_string();
    words.pop();
    let target_language = words[words.len() - 1].trim().to_string();
    words.pop();
    let source_text = words.join(" ").to_string();

    Ok((source_text, target_language, source_language))
}
