// Copyright 2022-2024 RecBox, Inc.
//
// This file is part of the rqn repository.
//
// ServerAccess is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by the 
// Free Software Foundation, either version 3 of the License, or (at your option)
// any later version.
// 
// ServerAccess is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY
// or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for
// more details.
// 
// You should have received a copy of the GNU General Public License along with
// ServerAccess. If not, see <https://www.gnu.org/licenses/>.

use google_cloud_storage::client::Client;
use google_cloud_storage::http::objects::download::Range;
use google_cloud_storage::http::objects::get::GetObjectRequest;
use google_cloud_storage::http::objects::list::ListObjectsRequest;
use std::collections::HashSet;
use std::fs;

pub type GameHandle = String;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct ServerClient {
    client: Client,
}

#[tokio::main]
pub async fn new_server_client() -> Result<ServerClient> {
    let gcp_client = Client::default().await?;
    Ok(ServerClient{client:gcp_client})
}

#[tokio::main]    
pub async fn get_dirs_in_bucket(client: &ServerClient, bucket: String) -> Result<Vec<GameHandle>> {
    let objects = client.client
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
pub async fn download_object(client: &ServerClient, bucket: String, object: String, download_location: &str) -> Result<()> {
    let data = client.client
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
    fs::write(download_location, &data).unwrap();
    Ok(())
}

