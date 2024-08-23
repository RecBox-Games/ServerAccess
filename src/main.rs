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

//mod server_access;
use server_access::*;

pub const BUCKET: &str = "gamenite-games-testing";
pub const DOWNLOAD_LOCATION: &str = "/run/requin/gcp_download";

fn main() {
    println!("Testing ServerAccess");
    let client = new_server_client().unwrap();
    let v = get_dirs_in_bucket(&client, BUCKET.to_string());
    println!("directories are {:?}", v.unwrap());
    download_object(&client, BUCKET.to_string(), "sims3/icon".to_string(), DOWNLOAD_LOCATION).unwrap();
    println!("check that an image was downloaded to {}", DOWNLOAD_LOCATION);
}
