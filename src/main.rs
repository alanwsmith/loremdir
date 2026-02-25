use anyhow::Result;
use rand::prelude::*;
use std::path::Path;
use std::path::PathBuf;

const WORDS: &str = include_str!("texts/words.txt");

#[derive(Debug)]
struct Dir {
    name: String,
    dirs: Vec<Dir>,
    files: Vec<String>,
}

impl Dir {
    pub fn new(remainder: usize) -> Dir {
        let files = (0..4).map(|_| format!("{}.txt", random_pair())).collect();
        let dirs = if remainder > 0 {
            (0..4).map(|_| Dir::new(remainder - 1)).collect()
        } else {
            vec![]
        };
        Dir {
            name: random_pair(),
            dirs,
            files,
        }
    }
}

fn main() -> Result<()> {
    let dirs: Vec<Dir> = (0..5).map(|_| Dir::new(2)).collect();
    let output_dir = PathBuf::from("lorem-dirs");
    if output_dir.try_exists().unwrap_or(false) {
        let _ = trash::delete(&output_dir);
    }
    dirs.iter().for_each(|dir| {
        let _ = build_tree(dir, &output_dir);
    });
    Ok(())
}

fn build_tree(dir: &Dir, incoming: &Path) -> Result<()> {
    let dir_path = incoming.join(&dir.name);
    for file in dir.files.iter() {
        let file_path = dir_path.join(file);
        let _ = write_file_with_mkdir(&file_path, &random_pair());
    }
    for dir in dir.dirs.iter() {
        let _ = build_tree(dir, &dir_path);
    }
    Ok(())
}

fn random_pair() -> String {
    [random_word(), random_word()].join("-").to_string()
}

fn random_word() -> String {
    let mut rng = rand::rng();
    WORDS
        .trim()
        .split("\n")
        .collect::<Vec<&str>>()
        .choose(&mut rng)
        .unwrap()
        .to_lowercase()
        .to_string()
}

pub fn write_file_with_mkdir(output_path: &PathBuf, content: &str) -> Result<()> {
    if let Some(parent_dir) = output_path.parent() {
        std::fs::create_dir_all(parent_dir)?;
    }
    std::fs::write(output_path, content)?;
    Ok(())
}
