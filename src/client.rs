use crate::types::{Id, Object};
use reqwest::Client;
use std::borrow::Cow;
use std::fmt;
use url::Url;

#[derive(Debug)]
pub struct Query {
    field: Cow<'static, str>,
    op: QueryOp,
    val: Cow<'static, str>,
}

impl Query {
    pub fn eq(field: impl Into<Cow<'static, str>>, val: impl Into<Cow<'static, str>>) -> Query {
        Query {
            field: field.into(),
            op: QueryOp::Eq,
            val: val.into(),
        }
    }

    pub fn ne(field: impl Into<Cow<'static, str>>, val: impl Into<Cow<'static, str>>) -> Query {
        Query {
            field: field.into(),
            op: QueryOp::Ne,
            val: val.into(),
        }
    }
}

impl fmt::Display for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.field)?;
        let op = match self.op {
            QueryOp::Eq => "=",
            QueryOp::Ne => "!=",
            QueryOp::Like => "~",
            QueryOp::NotLike => "!~",
            QueryOp::Lt => "<",
            QueryOp::Gt => ">",
            QueryOp::Le => "<=",
            QueryOp::Ge => ">=",
            QueryOp::RegExpr => "§",
        };
        f.write_str(op)?;
        f.write_str(&self.val)
    }
}

#[derive(Debug)]
pub enum QueryOp {
    Eq,
    Ne,
    Like,
    NotLike,
    Lt,
    Gt,
    Le,
    Ge,
    RegExpr,
}

struct GrocyBuilder<'a> {
    grocy: &'a Grocy,
    url: Url,
    query: Vec<Query>,
}

impl<'a> GrocyBuilder<'a> {
    fn new(grocy: &'a Grocy) -> GrocyBuilder<'a> {
        GrocyBuilder {
            grocy,
            url: grocy.url.clone().join("api").unwrap(),
            query: Vec::new(),
        }
    }

    fn path<'q>(mut self, path: impl IntoIterator<Item = &'q str>) -> Self {
        self.url.path_segments_mut().unwrap().extend(path);
        self
    }

    fn query(mut self, query: impl IntoIterator<Item = Query>) -> Self {
        self.url
            .query_pairs_mut()
            .extend_pairs(
                query
                    .into_iter()
                    .map(|query| ("query[]", query.to_string())),
            )
            .finish();
        self
    }

    async fn send(self) -> reqwest::Result<reqwest::Response> {
        self.grocy
            .client
            .get(self.url)
            .header("GROCY-API-KEY", &self.grocy.key)
            .header("Accept", "application/json")
            .send()
            .await
    }
}

/// Grocy API client. Connects to a Grocy instance and provides read/write access to it.
pub struct Grocy {
    url: Url,
    key: String,
    client: Client,
}

impl Grocy {
    /// Create a new client from a URL and API key.
    pub fn new(url: Url, key: String) -> Grocy {
        Grocy {
            url,
            key,
            client: Client::new(),
        }
    }

    fn get(&self) -> GrocyBuilder<'_> {
        GrocyBuilder::new(&self)
    }

    pub async fn objects_filtered<T: Object>(
        &self,
        query: impl IntoIterator<Item = Query>,
    ) -> reqwest::Result<Vec<T>> {
        self.get()
            .path(["objects", T::TYPE])
            .query(query)
            .send()
            .await?
            .json()
            .await
    }

    pub async fn objects<T: Object>(&self) -> reqwest::Result<Vec<T>> {
        self.get()
            .path(["objects", T::TYPE])
            .send()
            .await?
            .json()
            .await
    }

    pub async fn object<T: Object>(&self, id: Id<T>) -> reqwest::Result<T> {
        self.get()
            .path(["objects", T::TYPE, &id.into_raw().to_string()])
            .send()
            .await?
            .json()
            .await
    }
}
