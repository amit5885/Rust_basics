fn main(){
    let sentence = String::from("My name is Amit.");
    let first_word = get_first_word(sentence);
    print!("First word is: {}", first_word);
}

fn get_first_word(sentence: String/*parameter type*/) -> String /*return type*/{
    let mut ans = String::from("");
    for char in sentence.chars() {
        ans.push_str(char.to_string().as_str());
        if char == ' '{
            break;
        }
    }
    return ans;
}