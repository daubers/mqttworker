/* @generated and managed by dsync */

use crate::schema::*;
#[allow(unused)]
use diesel::*;

pub type ConnectionType = diesel::pg::PgConnection;

/// Struct representing a row in table `gpus`
#[derive(
    Debug,
    Clone,
    serde::Serialize,
    serde::Deserialize,
    diesel::Queryable,
    diesel::Selectable,
    diesel::QueryableByName,
    diesel::Identifiable,
)]
#[diesel(table_name=gpus, primary_key(id))]
pub struct Gpus {
    /// Field representing column `id`
    pub id: i32,
    /// Field representing column `name`
    pub name: String,
    /// Field representing column `memory`
    pub memory: Option<i64>,
}

/// Create Struct for a row in table `gpus` for [`Gpus`]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, diesel::Insertable)]
#[diesel(table_name=gpus)]
pub struct CreateGpus {
    /// Field representing column `id`
    pub id: i32,
    /// Field representing column `name`
    pub name: String,
    /// Field representing column `memory`
    pub memory: Option<i64>,
}

/// Update Struct for a row in table `gpus` for [`Gpus`]
#[derive(
    Debug, Clone, serde::Serialize, serde::Deserialize, diesel::AsChangeset, PartialEq, Default,
)]
#[diesel(table_name=gpus)]
pub struct UpdateGpus {
    /// Field representing column `name`
    pub name: Option<String>,
    /// Field representing column `memory`
    pub memory: Option<Option<i64>>,
}

/// Result of a `.paginate` function
#[derive(Debug, serde::Serialize)]
pub struct PaginationResult<T> {
    /// Resulting items that are from the current page
    pub items: Vec<T>,
    /// The count of total items there are
    pub total_items: i64,
    /// Current page, 0-based index
    pub page: i64,
    /// Size of a page
    pub page_size: i64,
    /// Number of total possible pages, given the `page_size` and `total_items`
    pub num_pages: i64,
}

impl Gpus {
    /// Insert a new row into `gpus` with a given [`CreateGpus`]
    pub fn create(db: &mut ConnectionType, item: &CreateGpus) -> diesel::QueryResult<Self> {
        use crate::schema::gpus::dsl::*;

        diesel::insert_into(gpus)
            .values(item)
            .get_result::<Self>(db)
    }

    /// Get a row from `gpus`, identified by the primary key
    pub fn read(db: &mut ConnectionType, param_id: i32) -> diesel::QueryResult<Self> {
        use crate::schema::gpus::dsl::*;

        gpus.filter(id.eq(param_id)).first::<Self>(db)
    }

    /// Update a row in `gpus`, identified by the primary key with [`UpdateGpus`]
    pub fn update(
        db: &mut ConnectionType,
        param_id: i32,
        item: &UpdateGpus,
    ) -> diesel::QueryResult<Self> {
        use crate::schema::gpus::dsl::*;

        diesel::update(gpus.filter(id.eq(param_id)))
            .set(item)
            .get_result(db)
    }

    /// Delete a row in `gpus`, identified by the primary key
    pub fn delete(db: &mut ConnectionType, param_id: i32) -> diesel::QueryResult<usize> {
        use crate::schema::gpus::dsl::*;

        diesel::delete(gpus.filter(id.eq(param_id))).execute(db)
    }
}
