use std::collections::HashMap;

pub fn detect_language(filename: &str, extension: Option<&str>) -> Option<String> {
    let extension_map = get_extension_language_map();
    
    // First try by extension
    if let Some(ext) = extension {
        if let Some(language) = extension_map.get(&ext.to_lowercase()) {
            return Some(language.to_string());
        }
    }
    
    // Then try by filename patterns
    let filename_lower = filename.to_lowercase();
    
    match filename_lower.as_str() {
        "makefile" | "gnumakefile" => Some("Makefile".to_string()),
        "dockerfile" => Some("Dockerfile".to_string()),
        "cmakelists.txt" => Some("CMake".to_string()),
        "cargo.toml" | "cargo.lock" => Some("TOML".to_string()),
        "package.json" | "package-lock.json" => Some("JSON".to_string()),
        "yarn.lock" => Some("YAML".to_string()),
        ".gitignore" | ".gitattributes" => Some("Git".to_string()),
        _ => None,
    }
}

fn get_extension_language_map() -> HashMap<String, String> {
    let mut map = HashMap::new();
    
    // Programming languages
    map.insert("rs".to_string(), "Rust".to_string());
    map.insert("py".to_string(), "Python".to_string());
    map.insert("js".to_string(), "JavaScript".to_string());
    map.insert("ts".to_string(), "TypeScript".to_string());
    map.insert("jsx".to_string(), "JavaScript".to_string());
    map.insert("tsx".to_string(), "TypeScript".to_string());
    map.insert("java".to_string(), "Java".to_string());
    map.insert("c".to_string(), "C".to_string());
    map.insert("cpp".to_string(), "C++".to_string());
    map.insert("cc".to_string(), "C++".to_string());
    map.insert("cxx".to_string(), "C++".to_string());
    map.insert("h".to_string(), "C".to_string());
    map.insert("hpp".to_string(), "C++".to_string());
    map.insert("cs".to_string(), "C#".to_string());
    map.insert("go".to_string(), "Go".to_string());
    map.insert("rb".to_string(), "Ruby".to_string());
    map.insert("php".to_string(), "PHP".to_string());
    map.insert("swift".to_string(), "Swift".to_string());
    map.insert("kt".to_string(), "Kotlin".to_string());
    map.insert("scala".to_string(), "Scala".to_string());
    map.insert("clj".to_string(), "Clojure".to_string());
    map.insert("hs".to_string(), "Haskell".to_string());
    map.insert("ml".to_string(), "OCaml".to_string());
    map.insert("fs".to_string(), "F#".to_string());
    map.insert("elm".to_string(), "Elm".to_string());
    map.insert("dart".to_string(), "Dart".to_string());
    map.insert("lua".to_string(), "Lua".to_string());
    map.insert("perl".to_string(), "Perl".to_string());
    map.insert("pl".to_string(), "Perl".to_string());
    map.insert("r".to_string(), "R".to_string());
    map.insert("matlab".to_string(), "MATLAB".to_string());
    map.insert("m".to_string(), "Objective-C".to_string());
    
    // Web technologies
    map.insert("html".to_string(), "HTML".to_string());
    map.insert("htm".to_string(), "HTML".to_string());
    map.insert("css".to_string(), "CSS".to_string());
    map.insert("scss".to_string(), "SCSS".to_string());
    map.insert("sass".to_string(), "Sass".to_string());
    map.insert("less".to_string(), "Less".to_string());
    map.insert("vue".to_string(), "Vue".to_string());
    
    // Markup and data formats
    map.insert("md".to_string(), "Markdown".to_string());
    map.insert("markdown".to_string(), "Markdown".to_string());
    map.insert("xml".to_string(), "XML".to_string());
    map.insert("json".to_string(), "JSON".to_string());
    map.insert("yaml".to_string(), "YAML".to_string());
    map.insert("yml".to_string(), "YAML".to_string());
    map.insert("toml".to_string(), "TOML".to_string());
    map.insert("ini".to_string(), "INI".to_string());
    map.insert("cfg".to_string(), "Config".to_string());
    map.insert("conf".to_string(), "Config".to_string());
    
    // Shell scripts
    map.insert("sh".to_string(), "Shell".to_string());
    map.insert("bash".to_string(), "Bash".to_string());
    map.insert("zsh".to_string(), "Zsh".to_string());
    map.insert("fish".to_string(), "Fish".to_string());
    map.insert("ps1".to_string(), "PowerShell".to_string());
    map.insert("bat".to_string(), "Batch".to_string());
    map.insert("cmd".to_string(), "Batch".to_string());
    
    // Database
    map.insert("sql".to_string(), "SQL".to_string());
    
    // Others
    map.insert("dockerfile".to_string(), "Dockerfile".to_string());
    map.insert("makefile".to_string(), "Makefile".to_string());
    map.insert("cmake".to_string(), "CMake".to_string());
    map.insert("gradle".to_string(), "Gradle".to_string());
    map.insert("sbt".to_string(), "SBT".to_string());
    
    map
}
