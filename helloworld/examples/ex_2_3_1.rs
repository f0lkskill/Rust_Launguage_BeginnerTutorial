
fn afunc(s: String) -> String{
    println!("get a : {}", s);
    s
}

fn main(){
    let s = String::from("hello world");
    let a = afunc(s);
    println!("a = {:?}", a);
}