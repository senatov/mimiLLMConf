use gpui::SharedString;
use gpui_kit::component::searchable_list::SearchableListItem;
use std::path::Path;

#[derive(Clone)]
pub struct Model {
    path: String,
    label: SharedString,
}

impl SearchableListItem for Model {
    type Value = String;
    fn title(&self) -> SharedString {
        self.label.clone()
    }
    fn value(&self) -> &String {
        &self.path
    }
}

pub fn items(paths: &[String]) -> Vec<Model> {
    let name = |path: &String| {
        Path::new(path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let mut counts = std::collections::HashMap::new();
    for path in paths {
        *counts.entry(name(path)).or_insert(0) += 1;
    }
    paths
        .iter()
        .map(|path| {
            let filename = name(path);
            let label = if counts[&filename] > 1 {
                path.clone()
            } else {
                filename
            };
            Model {
                path: path.clone(),
                label: label.into(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disambiguates_names_without_changing_values() {
        let paths = ["a/m.gguf", "b/m.gguf", "b/n.gguf"].map(String::from);
        let models = items(&paths);
        assert_eq!(models[0].title(), "a/m.gguf");
        assert_eq!(models[1].title(), "b/m.gguf");
        assert_eq!(models[2].title(), "n.gguf");
        assert_eq!(models[2].value(), &paths[2]);
    }
}
