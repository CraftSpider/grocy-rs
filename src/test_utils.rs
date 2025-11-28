use crate::Grocy;
use std::env;
use url::Url;

pub fn client() -> Grocy {
    let test_url = env::var("TEST_GROCY_URL").unwrap_or(String::from("http://localhost:4010/"));
    let test_url = Url::parse(&test_url).unwrap();
    let key = env::var("TEST_GROCY_API_KEY").expect("Test requires TEST_GROCY_API_KEY to be set");
    Grocy::new(test_url, key)
}
