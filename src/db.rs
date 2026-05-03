use std::collections::HashMap;

pub fn init() -> Box<HashMap<String, String>> {
    let s: HashMap<String, String> = HashMap::new();
    Box::new(s)
}

pub fn setKeyValue(ptr: &mut Box<HashMap<String, String>>, key: String, value: String) {
    println!("inserted {:?} : {:?}", key, value);
    ptr.insert(key, value);
}

pub fn getKeyValue<'a>(ptr: &'a Box<HashMap<String, String>>, key: &str) -> Option<&'a String> {
    let result = ptr.get(key);
    println!("value of {:?} => {:?}", key, result);
    result
}
pub fn deleteKeyValue(ptr: &mut Box<HashMap<String, String>>, key: String) {
    // println!("delete {:?} : ", key);
    // let k = key;
    ptr.remove(&key);
}
