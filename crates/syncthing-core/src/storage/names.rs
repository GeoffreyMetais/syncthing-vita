const SYNCTHING_MARKERS: [&str; 3] = [".stfolder", ".stignore", ".stversions"];

pub fn is_internal_name(name: &str) -> bool {
    name.starts_with(".syncthing")
        || name.starts_with("~syncthing~")
        || SYNCTHING_MARKERS.contains(&name)
}

pub fn is_syncable_name(name: &str) -> bool {
    !name.is_empty()
        && !name.chars().any(|c| c == '\\' || c.is_control())
        && name
            .split('/')
            .all(|comp| !comp.is_empty() && comp != "." && comp != ".." && !is_internal_name(comp))
}
