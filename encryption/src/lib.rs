const ASCII_UPPER_START: u32 = 65; 
const ASCII_UPPER_END: u32 = 90;
const ASCII_LOWER_START: u32 = 97;
const ASCII_LOWER_END: u32 = 122;
const NUMBER_OF_CHARS: u32 = 26;

pub fn vingenere(key: &str, message: &str) -> String {
    let mut secret = String::new();
    
    let key_chars: Vec<char> = key.chars().collect();
    let message_chars: Vec<char> = message.chars().collect();
    let mut key_index = 0;
    let mut letter_offset = 0;
    let mut should_shift: bool;

    for i in 0..message.len() {
        if is_lower(message_chars[i]) {
            letter_offset = ASCII_LOWER_START;
            should_shift = true;
        } else if is_upper(message_chars[i]) {
            letter_offset = ASCII_UPPER_START;
            should_shift = true;
        } else {
            should_shift = false
        }

        let shift_val = ((key_chars[key_index] as u32) % 32) - 1;
        let mut shifted_val = message_chars[i] as u32;

        if should_shift {
            shifted_val = shifted_val + shift_val - letter_offset;
            shifted_val %= NUMBER_OF_CHARS;
            shifted_val += letter_offset;
        }

        match char::from_u32(shifted_val) {
            Some(c) => secret.push(c),
            None => println!("Invalid Unicode Scaler Value"),
        }   

        key_index += 1;
        if key_index == key_chars.len() {
            key_index = 0;
        }  
    }

    secret 
}

pub fn get_reverse_key(key: &String) -> String {  
    let mut reverse_key = String::new();

    for i in key.chars() {
        let key_shit_val = ((i as u32) % 32) - 1;
        let reverse_shift_val = (NUMBER_OF_CHARS - key_shit_val) + ASCII_LOWER_START;
        match char::from_u32(reverse_shift_val) {
            Some(c) => reverse_key.push(c),
            None => println!("Invalid Unicode Scaler Value"),
        }   
    }
    reverse_key
}

pub fn is_lower(c: char) -> bool {
    if (c as u32) >= ASCII_LOWER_START 
    && (c as u32) <= ASCII_LOWER_END {
        return true
    }
    false
}

pub fn is_upper(c: char) -> bool {
    if (c as u32) >= ASCII_UPPER_START 
    && (c as u32) <= ASCII_UPPER_END {
        return true
    }
    false
}

pub fn is_alpha(c: char) -> bool {
    if !is_lower(c) && !is_upper(c) {
        return false;
    }
    true
}

pub fn contains_non_alpha(s: &String) -> bool {
    for i in s.chars() {
        if !is_alpha(i) {
            return true;
        }
    }
    false
}