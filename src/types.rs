use crate::Grocy;
use crate::client::Query;
use chrono::{NaiveDate, NaiveDateTime};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::fmt;
use std::marker::PhantomData;

mod de;

#[derive(Deserialize, Serialize)]
#[serde(transparent)]
pub struct Id<T>(u64, PhantomData<T>);

impl<T: Object> Id<T> {
    pub async fn resolve(self, grocy: &Grocy) -> reqwest::Result<T> {
        grocy.object::<T>(self).await
    }

    pub(crate) fn into_raw(self) -> u64 {
        self.0
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Id<T> {}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({})", self.0)
    }
}

impl<T> fmt::Display for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub trait Object: DeserializeOwned {
    const TYPE: &'static str;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Stock {
    pub id: Id<Stock>,
    pub product_id: Id<Product>,
    pub amount: f64,
    #[serde(with = "de::ymd_opt")]
    pub best_before_date: Option<NaiveDate>,
    #[serde(with = "de::ymd")]
    pub purchased_date: NaiveDate,
    pub stock_id: String,
    pub price: Option<f64>,
    pub open: f64,
    #[serde(with = "de::ymd_opt")]
    pub opened_date: Option<NaiveDate>,
    #[serde(with = "de::ymd_hms_opt")]
    pub row_created_timestamp: Option<NaiveDateTime>,
    pub location_id: Id<Location>,
    pub shopping_location_id: Option<Id<Location>>,
    pub note: Option<String>,
}

impl Stock {
    pub async fn product(&self, grocy: &Grocy) -> reqwest::Result<Product> {
        grocy.object::<Product>(self.product_id).await
    }
}

impl Object for Stock {
    const TYPE: &'static str = "stock";
}

#[derive(Copy, Clone, PartialEq, Debug, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum DueType {
    BestBefore = 1,
    Expiration = 2,
}

#[derive(Copy, Clone, PartialEq, Debug, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum PurchasePriceType {
    Unspecified = 1,
    UnitPrice = 2,
    TotalPrice = 3,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Product {
    pub id: Id<Product>,
    pub name: String,
    pub description: Option<String>,
    pub product_group_id: Option<u64>,
    #[serde(with = "de::int_bool")]
    pub active: bool,
    pub location_id: Id<Location>,
    pub shopping_location_id: Option<Id<Location>>,
    // TODO: Id<T>
    pub qu_id_purchase: u64,
    // TODO: Id<T>
    pub qu_id_stock: u64,
    pub min_stock_amount: f64,
    pub default_best_before_days: u64,
    pub default_best_before_days_after_open: u64,
    pub default_best_before_days_after_freezing: u64,
    pub default_best_before_days_after_thawing: u64,
    pub picture_file_name: Option<String>,
    #[serde(with = "de::int_bool")]
    pub enable_tare_weight_handling: bool,
    pub tare_weight: f64,
    #[serde(with = "de::int_bool")]
    pub not_check_stock_fulfillment_for_recipes: bool,
    pub parent_product_id: Option<Id<Product>>,
    pub calories: f64,
    #[serde(with = "de::int_bool")]
    pub cumulate_min_stock_amount_of_sub_products: bool,
    pub due_type: DueType,
    pub quick_consume_amount: f64,
    #[serde(with = "de::int_bool")]
    pub hide_on_stock_overview: bool,
    pub default_stock_label_type: u64,
    #[serde(with = "de::int_bool")]
    pub should_not_be_frozen: bool,
    #[serde(with = "de::int_bool")]
    pub treat_opened_as_out_of_stock: bool,
    #[serde(with = "de::int_bool")]
    pub no_own_stock: bool,
    pub default_consume_location_id: Option<Id<Location>>,
    #[serde(with = "de::int_bool")]
    pub move_on_open: bool,
    #[serde(with = "de::ymd_hms")]
    pub row_created_timestamp: NaiveDateTime,
    // TODO: Id<T>
    pub qu_id_consume: u64,
    #[serde(with = "de::int_bool")]
    pub auto_reprint_stock_label: bool,
    pub quick_open_amount: f64,
    pub qu_id_price: f64,
    #[serde(with = "de::int_bool")]
    pub disable_open: bool,
    pub default_purchase_price_type: PurchasePriceType,
}

impl Object for Product {
    const TYPE: &'static str = "products";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Recipe {
    pub id: Id<Recipe>,
    pub name: String,
    pub description: Option<String>,
    #[serde(with = "de::ymd_hms")]
    pub row_created_timestamp: NaiveDateTime,
    pub picture_file_name: Option<String>,
    pub base_servings: f64,
    pub desired_servings: f64,
    #[serde(with = "de::int_bool")]
    pub not_check_shoppinglist: bool,
    #[serde(rename = "type")]
    pub ty: String,
    pub product_id: Option<Id<Product>>,
}

impl Recipe {
    pub async fn ingredients(&self, grocy: &Grocy) -> reqwest::Result<Vec<RecipePos>> {
        grocy
            .objects_filtered::<RecipePos>([Query::eq("recipe_id", self.id.to_string())])
            .await
    }
}

impl Object for Recipe {
    const TYPE: &'static str = "recipes";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipePos {
    pub id: Id<RecipePos>,
    pub recipe_id: Id<Recipe>,
    pub product_id: Id<Product>,
    pub amount: f64,
    pub note: Option<String>,
    // TODO: Id<T>
    pub qu_id: u64,
    #[serde(with = "de::int_bool")]
    pub only_check_single_unit_in_stock: bool,
    pub ingredient_group: Option<String>,
    #[serde(with = "de::int_bool")]
    pub not_check_stock_fulfillment: bool,
    #[serde(with = "de::ymd_hms")]
    pub row_created_timestamp: NaiveDateTime,
    pub variable_amount: Option<String>,
    pub price_factor: f64,
    #[serde(with = "de::int_bool")]
    pub round_up: bool,
}

impl Object for RecipePos {
    const TYPE: &'static str = "recipes_pos";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Location {
    id: Id<Location>,
    name: String,
    decsription: Option<String>,
    #[serde(with = "de::ymd_hms")]
    row_created_timestamp: NaiveDateTime,
    #[serde(with = "de::int_bool")]
    is_freezer: bool,
    #[serde(with = "de::int_bool")]
    active: bool,
}

impl Object for Location {
    const TYPE: &'static str = "locations";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuantityUnit {
    id: Id<QuantityUnit>,
    name: String,
    description: Option<String>,
    #[serde(with = "de::ymd_hms")]
    row_created_timestamp: NaiveDateTime,
    name_plural: String,
    plural_forms: Option<Vec<String>>,
    #[serde(with = "de::int_bool")]
    active: bool,
}

impl Object for QuantityUnit {
    const TYPE: &'static str = "quantity_units";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuantityUnitConversion {
    id: Id<QuantityUnitConversion>,
    from_qu_id: Id<QuantityUnit>,
    to_qu_id: Id<QuantityUnit>,
    factor: f64,
    product_id: Option<Id<Product>>,
    #[serde(with = "de::ymd_hms")]
    row_created_timestamp: NaiveDateTime,
}

impl Object for QuantityUnitConversion {
    const TYPE: &'static str = "quantity_unit_conversions";
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils;

    #[tokio::test]
    async fn test_stock() {
        let client = test_utils::client();

        let stock = client.objects::<Stock>().await.unwrap();
        assert!(!stock.is_empty());
        stock[0].product(&client).await.unwrap();
    }

    #[tokio::test]
    async fn test_recipes() {
        let client = test_utils::client();

        let recipes = client.objects::<Recipe>().await.unwrap();
        assert!(!recipes.is_empty());
        dbg!(recipes[0].ingredients(&client).await.unwrap());
    }
}
