import json
from haversine import haversine_meters

def get_lanes_per_side(lanes_side, lanes_tot):
    if lanes_side is not None:
        return lanes_side
    elif lanes_tot is None:
        return None
    elif lanes_tot % 2 == 0:
        return lanes_tot // 2
    else:
        return None

def safe_int(val):
    try:
        return int(val)
    except (TypeError, ValueError):
        return None

def is_oneway(val):
    try:
        if val == 'yes':
            return True
        return False
    except (TypeError, ValueError):
        return False

p_nodes = {}
p_edges = []

node_json = {}
street_segments = {}


with open('test.geojson', 'r') as read_file:
    data = json.load(read_file)

for element in data['elements']:
# element = data['elements'][0]
    tags = element['tags']
    nodes = element['nodes']
    geometry = element['geometry']

    nodes_tmp = {}
    dists_tmp = []
    for index, node in enumerate(nodes):
        nodes_tmp[str(node)] = {
            "lat": geometry[index]['lat'],
            "lon": geometry[index]['lon'],
        }

        if index > 0:
            dists_tmp.append(
                haversine_meters(
                    geometry[index-1]['lat'], geometry[index-1]['lon'],
                    geometry[index]['lat'], geometry[index]['lon']
                )
            )

    p_nodes.update(nodes_tmp)


    nodes_list = list(map(int, nodes_tmp.keys()))
    street_segments[len(street_segments)] = {
        "id": int(element['id']),
        "name": tags['name'],
        "from": nodes_list[0],
        "to": nodes_list[-1],
        "prev": { "key": None, "pos": None},
        "next": { "key": None, "pos": None},
        "geometry": nodes_list,
        "highway": tags['highway'],
        "maxspeed": int(tags.get('maxspeed', 50)),
        "oneway": is_oneway(tags.get('oneway')),
        "lanes": int(tags.get('lanes', 1)),
        "lanes_f": safe_int(tags.get('lanes:forward')),
        "lanes_b": safe_int(tags.get('lanes:backward')),
        "turn_lanes": tags.get('turn:lanes'),
        "turn_lanes_f": get_lanes_per_side(tags.get('turn:lanes:forward'), tags.get('turn:lanes')),
        "turn_lanes_b": get_lanes_per_side(tags.get('turn:lanes:backward'), tags.get('turn:lanes')),
        "surface": tags.get('surface'),
        "len_m": round(sum(dists_tmp), 2),
        "len_segments_m": dists_tmp,
        "tags": None,
    }

def safe_index(lst, value):
    try:
        return lst.index(value)
    except ValueError:
        return None


for segment_key in street_segments:
    segment = street_segments[segment_key]
    s_from = segment['from']
    s_to = segment['to']
    for segment2_key in street_segments:
        if segment2_key != segment_key:
            segment2 = street_segments[segment2_key]

            match_index = safe_index(segment2['geometry'], s_from)
            if match_index is not None:
                segment['prev']['pos'] = match_index
                segment['prev']['key'] = segment2_key

            match_index = safe_index(segment2['geometry'], s_to)
            if match_index is not None:
                segment['next']['pos'] = match_index
                segment['next']['key'] = segment2_key


output_data = {
    "street_segments": street_segments,
    "nodes": p_nodes,
    "node_count": len(p_nodes),
}

print(json.dumps(output_data, indent=4))
with open("leinestrasse.json", "w") as file:
    json.dump(output_data, file, indent=4, ensure_ascii=True)

metadata = {
    "metadata": {
        "source": "Overpass API",
        "area": "Leipzig",
        "osm_version": "0.6"
    }
}