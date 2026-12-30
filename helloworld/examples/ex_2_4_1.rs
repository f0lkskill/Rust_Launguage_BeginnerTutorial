
fn _main1(){
    let mut s: String = String::from("中国人");
    s.insert(3,'a');
    println!("{:?}", s);
}

fn _main2() {
    let mut s: String = String::from("CCB");
    println!("original str: {}", s);
    // push
    s.push('!');
    println!("after push: {}", s);
    // insert
    s.insert(0, 'F');
    println!("after insert: {}", s);
    // remove
    s.remove(0);
    println!("after remove: {}", s);
    // replace
    let s: String = s.replace('C', "操");
    println!("after replace: {}", s);
}

fn main() {
    // 通过 \ + 字符的十六进制表示，转义输出一个字符
    let byte_escape = "I'm writing \x52\x75\x73\x74!";
    println!("What are you doing\x3F (\\x3F means ?) {}", byte_escape);

    // \u 可以输出一个 unicode 字符
    let unicode_codepoint = "\u{211D}";
    let character_name = "\"DOUBLE-STRUCK CAPITAL R\"";

    println!(
        "Unicode character {} (U+211D) is called {}",
        unicode_codepoint, character_name
    );

    // 换行了也会保持之前的字符串格式
    // 使用\忽略换行符
    let long_string = "String literals
                        can span multiple lines.
                        The linebreak and indentation here ->\
                        <- can be escaped too!";
    println!("{}", long_string);
}