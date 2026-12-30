use crate::models::Catalog;
use minijinja::{Environment, UndefinedBehavior};
use std::{collections::HashSet, fs, path::Path};

type Error = Box<dyn std::error::Error>;

fn safe_name(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('.')
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

impl Catalog {
    pub fn load(root: &Path) -> Result<Self, Error> {
        let read = |path| fs::read_to_string(root.join(path));
        let mut c = Self {
            links: serde_json::from_str(&read("content/links.json")?)?,
            projects: serde_json::from_str(&read("content/projects.json")?)?,
            skills: serde_json::from_str(&read("content/skills.json")?)?,
            experience: serde_json::from_str(&read("content/experience.json")?)?,
            media: serde_json::from_str(&read("public/media/manifest.json")?)?,
        };
        if !c.links.github.starts_with("https://github.com/")
            || c.links
                .sites
                .iter()
                .any(|s| s.url != format!("https://{}", s.domain))
        {
            return Err("Tautan situs tidak sah".into());
        }
        let mut slugs = HashSet::new();
        for p in &c.projects {
            if !slugs.insert(&p.slug)
                || !safe_name(&p.slug)
                || p.slug.contains('.')
                || p.media.is_empty()
                || p.media.iter().any(|key| !c.media.contains_key(key))
                || p.external
                    .as_ref()
                    .is_some_and(|url| !url.starts_with("https://"))
                || !safe_name(&p.artifact)
                || !root.join("public/artifacts").join(&p.artifact).is_file()
            {
                return Err(format!("Periksa proyek {}", p.slug).into());
            }
        }
        for entry in &c.experience {
            if !c.media.contains_key(&entry.media) {
                return Err("Entri media pengalaman hilang".into());
            }
        }
        for item in c.media.values_mut() {
            if item.width == 0 || item.height == 0 || item.alt.trim().is_empty() {
                return Err(format!("Dimensi atau deskripsi {} tidak sah", item.id).into());
            }
            if let Some(src) = &item.src {
                let name = src
                    .strip_prefix("/media/")
                    .filter(|s| safe_name(s))
                    .ok_or("Path media tidak sah")?;
                if !root.join("public/media").join(name).is_file() {
                    eprintln!("Media {} belum tersedia", item.id);
                    item.src = None;
                }
            }
        }
        Ok(c)
    }
}

pub fn templates(root: &Path) -> Result<Environment<'static>, Error> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    for file in fs::read_dir(root.join("templates"))? {
        let path = file?.path();
        if path.extension().is_some_and(|ext| ext == "html") {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("Nama templat tidak sah")?;
            env.add_template_owned(name.to_owned(), fs::read_to_string(&path)?)?;
        }
    }
    Ok(env)
}
