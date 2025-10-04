// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod osm;

#[tokio::main]
async fn main() {
    println!("osm::fetch_osm_data");
    osm::fetch_osm_data("").await;

    // tra_ficki_lib::run()


}
