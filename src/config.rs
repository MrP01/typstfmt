use serde::Deserialize;
use serde::Serialize;
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub indent_space: usize,
    pub max_line_length: usize,
    /// If enabled, when breaking arguments, it will try to keep more on one
    /// line.
    pub experimental_args_breaking_consecutive: bool,
    /// If enabled, reflows prose to `max_line_length`. Code is broken either way.
    pub line_wrap: bool,
    /// If enabled, multi-line arguments stay broken if the source breaks after the
    /// opening parenthesis, and `table`/`grid` cells sharing a line stay together.
    pub keep_source_breaks: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // this being strictly > to 1 is assumed.
            indent_space: 2,
            // these two match the defaults of the tinymist extension.
            max_line_length: 120,
            line_wrap: false,
            experimental_args_breaking_consecutive: false,
            keep_source_breaks: false,
        }
    }
}

impl Config {
    pub fn from_toml(s: &str) -> Result<Self, String> {
        toml::from_str(s).map_err(|e| e.message().to_string())
    }

    pub fn default_toml() -> String {
        toml::to_string_pretty(&Self::default()).unwrap()
    }
}
