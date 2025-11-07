use std::io::Write;
use std::{collections::HashMap, fs::File, io::BufRead, path::Path};

#[derive(serde::Serialize)]
struct RegionResourceBuildings {
    region: String,
    resource: String,
    buildings: Vec<String>,
}

fn main() {
    let input_folder = Path::new("D:\\modding\\total war\\tob\\reforged");

    // each region can have multiple buildings
    // id	building_superchain	slot_template
    let region_to_buildings = Path::new(
        "db\\slot_template_to_building_superchain_junctions_tables\\slot_template_to_building_superchain_junctions.tsv",
    );

    // each region can have one resource
    // key	resource
    let region_to_resources = Path::new("db\\slot_templates_tables\\slot_templates.tsv");

    // read the region to buildings mapping
    // region -> [building_superchain]
    let region_building_map = read_region_to_buildings(&input_folder.join(region_to_buildings));

    // read the region to resources mapping
    // region -> resource
    let region_resource_map = read_region_to_resources(&input_folder.join(region_to_resources));

    // now check if the region building map contains an entry that is called the same as a resource
    let log_file = "log.txt";
    let mut log_file = File::create(log_file).expect("Could not create log file");
    let mut no_matches: Vec<RegionResourceBuildings> = Vec::new();

    let custom_resource_building_map: HashMap<String, String> = HashMap::from([
        ("res_vik_saint".to_string(), "vik_monastery".to_string()),
        ("res_vik_farm".to_string(), "vik_pasture".to_string()),
        ("res_vik_leather".to_string(), "vik_hunting".to_string()),
        ("res_vik_fort".to_string(), "vik_great_hall".to_string()),
        // TODO res_vik_saint_gold can have multiple buildings
    ]);

    let mut resource_to_building_map: HashMap<String, String> = HashMap::new();

    for (region, buildings) in region_building_map.iter() {
        if let Some(resource) = region_resource_map.get(region) {
            if resource.is_empty() {
                continue;
            }

            // println!(
            //     "Region: {}, Resource: {}, Buildings: {:?}",
            //     region, resource, buildings
            // );
            writeln!(
                log_file,
                "Region: {}, Resource: {}, Buildings: {:?}",
                region, resource, buildings
            )
            .expect("Could not write to log file");

            // check if the buildings contain the resource name
            if buildings.iter().any(|b| b.contains(resource)) {
                println!("  -> Match found: {} -> {:?}", resource, buildings);
            } else {
                // also check if we can trim "_res" from the resource and find a match
                // e.g. res_vik_iron, Buildings: ["vik_iron"]
                let trimmed_resource = resource.trim_start_matches("res_");
                if buildings.iter().any(|b| b.contains(trimmed_resource)) {
                    println!(
                        "  -> Match found with trimmed resource: {} -> {:?}",
                        resource, buildings
                    );

                    assert!(buildings.len() == 1);
                    resource_to_building_map
                        .insert(resource.clone(), buildings.first().unwrap().clone());
                } else {
                    // also check custom mappings
                    if let Some(custom_building) = custom_resource_building_map.get(resource) {
                        if buildings.iter().any(|b| b.contains(custom_building)) {
                            println!(
                                "  -> Match found with custom mapping: {} -> {:?}",
                                resource, buildings
                            );

                            assert!(buildings.len() == 1);
                            resource_to_building_map
                                .insert(resource.clone(), buildings.first().unwrap().clone());
                        } else {
                            // println!("  -> No match found.");
                            writeln!(log_file, "  -> No match found.")
                                .expect("Could not write to log file");

                            no_matches.push(RegionResourceBuildings {
                                region: region.clone(),
                                resource: resource.clone(),
                                buildings: buildings.clone(),
                            });
                        }
                    } else {
                        // ignore res_vik_saint_gold for now
                        if resource == "res_vik_saint_gold" {
                            continue;
                        }

                        // ignore if resource ends with _gold
                        if resource.ends_with("_gold") {
                            continue;
                        }

                        // println!("  -> No match found.");
                        writeln!(log_file, "  -> No match found.")
                            .expect("Could not write to log file");

                        no_matches.push(RegionResourceBuildings {
                            region: region.clone(),
                            resource: resource.clone(),
                            buildings: buildings.clone(),
                        });
                    }
                }
            }
        }
    }

    {
        // write file to json
        let json = serde_json::to_string_pretty(&no_matches).expect("Could not serialize to JSON");
        std::fs::write("no_matches.json", json).expect("Could not write to no_matches.json");
    }

    {
        // write file to json
        let json = serde_json::to_string_pretty(&resource_to_building_map)
            .expect("Could not serialize to JSON");
        std::fs::write("resource_to_building_map.json", json)
            .expect("Could not write to resource_to_building_map.json");
    }

    // print db entries for no matches

    for entry in no_matches.iter() {
        // id    building_superchain	slot_template

        // try to find a correct building from the resource_to_building_map
        let correct_building = if let Some(building) = resource_to_building_map.get(&entry.resource)
        {
            building.clone()
        } else {
            "UNKNOWN_BUILDING".to_string()
        };

        println!("TODO_ID\t{}\t{}", correct_building, entry.region);
    }
}

fn read_region_to_resources(region_to_resources: &std::path::PathBuf) -> HashMap<String, String> {
    let mut region_resource_map: HashMap<String, String> = HashMap::new();
    let file = std::fs::File::open(region_to_resources).expect("Failed to open file");
    let reader = std::io::BufReader::new(file);

    // first line is header
    for (index, line) in reader.lines().enumerate() {
        let line = line.expect("Failed to read line");
        if index == 0 {
            continue; // skip header
        }

        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 2 {
            continue; // skip malformed lines
        }

        // key, resource
        let region = parts[0].to_string();
        let resource = parts[1].to_string();
        region_resource_map.insert(region, resource);
    }

    region_resource_map
}

fn read_region_to_buildings(region_to_buildings: &Path) -> HashMap<String, Vec<String>> {
    let mut region_building_map: HashMap<String, Vec<String>> = HashMap::new();

    // Read the TSV file and populate the HashMap
    let file = std::fs::File::open(region_to_buildings).expect("Failed to open file");
    let reader = std::io::BufReader::new(file);

    // first line is header
    for (index, line) in reader.lines().enumerate() {
        let line = line.expect("Failed to read line");
        if index == 0 {
            continue; // skip header
        }
        // if line starts with #, skip it
        if line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 {
            continue; // skip malformed lines
        }

        // id, building_superchain, slot_template
        let region = parts[2].to_string();
        let building = parts[1].to_string();
        region_building_map
            .entry(region)
            .or_default()
            .push(building);
    }

    region_building_map
}
