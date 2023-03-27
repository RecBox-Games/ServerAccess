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
