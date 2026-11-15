use directories::ProjectDirs;

pub fn get_project_dirs() -> ProjectDirs {
    directories::ProjectDirs::from("org", "oliveinteractive", "olive")
        .expect("failed to get project directories")
}
