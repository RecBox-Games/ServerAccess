use google_cloud_storage::client::Client;
use google_cloud_storage::http::objects::download::Range;
use google_cloud_storage::http::objects::get::GetObjectRequest;
use google_cloud_storage::http::objects::list::ListObjectsRequest;
use std::collections::HashSet;
use std::fs;

pub type GameHandle = String;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
pub async fn new_gcp_client() -> Result<Client> {
    let gcp_client = Client::default().await?;
    Ok(gcp_client)
}

#[tokio::main]    
pub async fn get_dirs_in_bucket(gcp_client: &Client, bucket: String) -> Result<Vec<GameHandle>> {
    let objects = gcp_client
        .list_objects(
            &ListObjectsRequest {
                bucket,
                ..Default::default()
            },
            None,
        )
        .await?;
    let object_names: Vec<String> = objects.items.unwrap().into_iter().map(|item| item.name).collect();
    let mut dir_set: HashSet<String> = HashSet::new();
    for name in object_names {
        let name_parts: Vec<&str> = name.split("/").collect();
        let dir_name = name_parts[0].to_string(); //split guaruntees 1 element
        dir_set.insert(dir_name);
    }
    Ok(dir_set.into_iter().collect())
}

#[tokio::main]    
pub async fn download_object(gcp_client: &Client, bucket: String, object: String, download_location: &str) -> Result<()> {
    let data = gcp_client
        .download_object(
            &GetObjectRequest {
                bucket,
                object,
                ..Default::default()
            },
            &Range::default(),
            None,
        )
        .await?;
    fs::write(download_location, &data)?;
    Ok(())
}

