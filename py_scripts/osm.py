import requests
import json
import haversine
from haversine import haversine_meters

road_types = ["primary", "secondary", "tertiary"]
def get_road_type():
    return "|".join(road_types)

leipzig_area = """
    relation[name="Leipzig"][boundary="administrative"]->.leipzig_rel;
    .leipzig_rel map_to_area->.leipzig_area;
"""
markkleeberg_area = """
    relation[name="Markkleeberg"][boundary="administrative"]->.mkk_rel;
    .mkk_rel map_to_area->.mkk_area;
"""

def district(name):
    return f'relation[boundary="administrative"][name="{name}"](area.leipzig_area)->.r1; .r1 map_to_area->.a1;'

def street_by_name(name, area="leipzig_area", types=None):
    return f'way[highway={types}][name="{name}"](area.{area});'


query = """
    [out: json][timeout: 25];
    area[name = "Leipzig"];
    node(194417010);
    way(bn);
    out geom;
"""

query2 = f"""
    [out: json][timeout: 25];
        
    relation[name="Leipzig"][boundary="administrative"]->.leipzig_rel;
    .leipzig_rel map_to_area->.leipzig_area;
    relation[name="Markkleeberg"][boundary="administrative"]->.mkk_rel;
    .mkk_rel map_to_area->.mkk_area;

    relation[boundary="administrative"][name="Dölitz-Dösen"](area.leipzig_area)->.r1; .r1 map_to_area->.a1;
    
    (  
        way[highway~"primary|secondary|tertiary|residential|service"][name="Leinestraße"](area.leipzig_area);
        way[highway~"primary|secondary|tertiary|residential|service"][name="Leinestraße"](area.mkk_area);
    );
    
    out geom;
"""

query3 = f"""
    [out: json][timeout: 25];
    
    {leipzig_area}
    {markkleeberg_area}
    
    {district("Dölitz-Dösen")}
    (
    {street_by_name("Leinestraße", "leipzig_area", get_road_type())}
    {street_by_name("Leinestraße", "markkleeberg_area", get_road_type())}
    );
    
    out geom;
"""


response = requests.post("https://overpass-api.de/api/interpreter", data={"data": query2})
print(json.dumps(response.json(), indent=4))
with open("test.geojson", "w") as file:
    json.dump(response.json(), file, indent=4, ensure_ascii=True)


# {
#   "nodes": {
#     "123": { "lat": 51.3, "lon": 12.4 },
#     "124": { "lat": 51.301, "lon": 12.402 },
#     ...
#   },
#   "edges": [
#     {
#       "id": "way/1001",
#       "from": "123",
#       "to": "124",
#       "geometry": [ "123", "124", "125" ],  // node IDs
#       "name": "Karl-Liebknecht-Straße",
#       "highway": "primary",
#       "maxspeed": 50,
#       "oneway": true,
#       "lanes": 2,
#       "turn_lanes": "left|through|right",  // optional
#       "surface": "asphalt",
#       "length_m": 42.3,
#       "tags": { "bicycle": "yes", "bus": "yes" } // optional
#     },
#     ...
#   ],
#   "turn_restrictions": [
#     {
#       "from": "edge/1001",
#       "via": "node/567",
#       "to": "edge/1002",
#       "type": "no_left_turn"
#     }
#   ],
#   "metadata": {
#     "source": "Overpass API",
#     "downloaded_at": "2025-10-03T12:34:56Z",
#     "area": "Leipzig",
#     "osm_version": "0.6"
#   }
# }


# [out: json][timeout: 25];
# // gather
# results
#
# relation[name = "Leipzig"][boundary = "administrative"]->.leipzig_rel;
# .leipzig_rel
# map_to_area->.leipzig_area;
#
# relation
# [boundary = "administrative"]
# [name = "Lindenau"]
# (area.leipzig_area)
# ->.r1;.r1
# map_to_area->.a1;
# relation
# [boundary = "administrative"]
# [name = "Altwest"]
# (area.leipzig_area)
# ->.r2;.r2
# map_to_area->.a2;
# relation
# [boundary = "administrative"]
# [name = "West"]
# (area.leipzig_area)
# ->.r3;.r3
# map_to_area->.a3;
# (
#     // way[highway][name="Lützner Straße"];
#     // way[highway][name="Bernhard-Göring-Straße"](area.leipzig_area);
# // way[highway][name = "Lützner Straße"](area.a1);
# // way[highway][name = "Lützner Straße"](area.a2);
# way[highway][name = "Karl-Liebknecht-Straße"](area.leipzig_area);
#
# );
#
# // relation[boundary = "administrative"](area.leipzig_area);
# out
# geom;