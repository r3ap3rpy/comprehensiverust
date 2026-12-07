#[derive(Debug)]
enum Language {
    Rust,
    Java,
    Perl,
}
#[derive(Clone, Debug)]
struct Dependency {
    name: String,
    version_expression: String,
}
#[derive(Debug)]
struct Package {
    name: String,
    version: String,
    authors: Vec<String>,
    dependencies: Vec<Dependency>,
    language: Option<Language>,
}
impl Package {
    fn to_dependency(&self) -> Dependency {
        Dependency {
            name: self.name.clone(),
            version_expression: self.version.clone(),
        }
    }
}
struct PackageBuilder(Package);
impl PackageBuilder {
    fn new(name: impl Into<String>) -> Self {
        Self(Package {
            name: name.into(),
            version: "0.1".into(),
            authors: Vec::new(),
            dependencies: Vec::new(),
            language: None,
        })
    }
    fn version(mut self, version: impl Into<String>) -> Self {
        self.0.version = version.into();
        self
    }
    fn authors(mut self, authors: Vec<String>) -> Self {
        self.0.authors = authors;
        self
    }
    fn dependency(mut self, dependency: Dependency) -> Self {
        self.0.dependencies.push(dependency);
        self
    }
    fn language(mut self, language: Language) -> Self {
        self.0.language = Some(language);
        self
    }
    fn build(self) -> Package {
        self.0
    }
}
fn main() {
    let base64 = PackageBuilder::new("base64").version("0.13").build();
    dbg!(&base64);
    let log = PackageBuilder::new("log").version("0.4").language(Language::Rust).build();
    dbg!(&log);
    let serde = PackageBuilder::new("serde")
        .authors(vec!["djmitche".into()])
        .version(String::from("4.0"))
        .dependency(base64.to_dependency())
        .dependency(log.to_dependency())
        .build();
    dbg!(&serde);
}
