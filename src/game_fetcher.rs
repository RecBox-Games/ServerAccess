use google_cloud_storage::client::Client;
use google_cloud_storage::http::objects::download::Range;
use google_cloud_storage::http::objects::get::GetObjectRequest;
use google_cloud_storage::http::objects::list::ListObjectsRequest;
use google_cloud_storage::http::objects::list::ListObjectsResponse;
use google_cloud_storage::http::objects::Object;
use google_cloud_storage::http::Error;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub const DOWNLOAD_LOCATION: &str = "/run/gcp_download";
pub type GameHandle = String;

#[tokio::main]
async pub fn new_gcp_client() -> Result<Client, Error> {
    let gcp_client = Client::default().await?;
    Ok(gcp_client)
}

#[tokio::main]    
async pub fn get_dirs_in_bucket(gcp_client: &Client) -> Vec<GameHandle> {
    let objects = self.gcp_client
        .list_objects(
            &ListObjectsRequest {
                bucket: "recbox-game-object-v1".to_string(),
                ..Default::default()
            },
            None,
        )
        .await.items().unwrap();
    
    println!("{:?}", objects);
    vec![]
}

