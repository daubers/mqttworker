/* @generated and managed by dsync */

use crate::models::workers::Workers;
use crate::schema::*;
#[allow(unused)]
use diesel::*;

pub type ConnectionType = diesel::pg::PgConnection;

/// Struct representing a row in table `worker_to_gpus`
#[derive(
    Debug,
    Clone,
    serde::Serialize,
    serde::Deserialize,
    diesel::Queryable,
    diesel::Selectable,
    diesel::QueryableByName,
    diesel::Associations,
    diesel::Identifiable,
)]
#[diesel(table_name=worker_to_gpus, primary_key(id), belongs_to(Workers, foreign_key=worker_id))]
pub struct WorkerToGpus {
    /// Field representing column `id`
    pub id: i32,
    /// Field representing column `worker_id`
    pub worker_id: Option<i32>,
}

/// Create Struct for a row in table `worker_to_gpus` for [`WorkerToGpus`]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, diesel::Insertable)]
#[diesel(table_name=worker_to_gpus)]
pub struct CreateWorkerToGpus {
    /// Field representing column `id`
    pub id: i32,
    /// Field representing column `worker_id`
    pub worker_id: Option<i32>,
}

/// Update Struct for a row in table `worker_to_gpus` for [`WorkerToGpus`]
#[derive(
    Debug, Clone, serde::Serialize, serde::Deserialize, diesel::AsChangeset, PartialEq, Default,
)]
#[diesel(table_name=worker_to_gpus)]
pub struct UpdateWorkerToGpus {
    /// Field representing column `worker_id`
    pub worker_id: Option<Option<i32>>,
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

impl WorkerToGpus {
    /// Insert a new row into `worker_to_gpus` with a given [`CreateWorkerToGpus`]
    pub fn create(db: &mut ConnectionType, item: &CreateWorkerToGpus) -> diesel::QueryResult<Self> {
        use crate::schema::worker_to_gpus::dsl::*;

        diesel::insert_into(worker_to_gpus)
            .values(item)
            .get_result::<Self>(db)
    }

    /// Get a row from `worker_to_gpus`, identified by the primary key
    pub fn read(db: &mut ConnectionType, param_id: i32) -> diesel::QueryResult<Self> {
        use crate::schema::worker_to_gpus::dsl::*;

        worker_to_gpus.filter(id.eq(param_id)).first::<Self>(db)
    }

    /// Update a row in `worker_to_gpus`, identified by the primary key with [`UpdateWorkerToGpus`]
    pub fn update(
        db: &mut ConnectionType,
        param_id: i32,
        item: &UpdateWorkerToGpus,
    ) -> diesel::QueryResult<Self> {
        use crate::schema::worker_to_gpus::dsl::*;

        diesel::update(worker_to_gpus.filter(id.eq(param_id)))
            .set(item)
            .get_result(db)
    }

    /// Delete a row in `worker_to_gpus`, identified by the primary key
    pub fn delete(db: &mut ConnectionType, param_id: i32) -> diesel::QueryResult<usize> {
        use crate::schema::worker_to_gpus::dsl::*;

        diesel::delete(worker_to_gpus.filter(id.eq(param_id))).execute(db)
    }
}
