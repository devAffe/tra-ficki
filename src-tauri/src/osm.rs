use reqwest::Client;
use serde_json::Value;

struct OSM {

}


pub async fn get_node(node_id: u32) -> Result<Value, String> {
    let query = r#"
        [out:json][timeout:25];
        area[name="Leipzig"];
        node(194417010);way(bn);
        out geom;
    "#;

    fetch_osm_data(query).await
}

pub async fn fetch_osm_data(query: &str) -> Result<Value, String> {
    println!("query: {}", query);
    let client = Client::new();

    let query = r#"
        [out:json][timeout:25];
        area[name="Leipzig"];
        node(194417010);way(bn);
        out geom;
    "#;
    
    let res = client
        .post("https://overpass-api.de/api/interpreter")
        .form(&[("data", query)])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let json: Value = res.json().await.map_err(|e| e.to_string())?;
    
    println!("result:\n{:#?}", json);

    Ok(json)
}