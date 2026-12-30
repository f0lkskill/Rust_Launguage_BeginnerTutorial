
fn _main1(){
    let mut s: String = String::from("中国人");
    s.insert(3,'a');
    println!("{:?}", s);
}

fn main() {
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