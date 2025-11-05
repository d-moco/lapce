use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    str::FromStr,
};

use floem::{peniko::Color, prelude::palette::css};
use serde::{Deserialize, Serialize};

use super::color::LoadThemeError;

#[derive(Debug, Clone, Default)]
pub enum ThemeColorPreference {
    #[default]
    Light,
    Dark,
    HighContrastDark,
    HighContrastLight,
}

/// Holds all the resolved theme variables
#[derive(Debug, Clone, Default)]
pub struct ThemeBaseColor(HashMap<String, Color>);
impl ThemeBaseColor {
    pub fn get(&self, name: &str) -> Option<Color> {
        self.0.get(name).map(ToOwned::to_owned)
    }
}

pub const THEME_RECURSION_LIMIT: usize = 6;

#[derive(Debug, Clone, Default)]
pub struct ThemeColor {
    pub color_preference: ThemeColorPreference,
    pub base: ThemeBaseColor,
    pub syntax: HashMap<String, Color>,
    pub ui: HashMap<String, Color>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ThemeBaseConfig(pub BTreeMap<String, String>);

impl ThemeBaseConfig {
    /// Resolve the variables in this theme base config into the actual colors.  
    /// The basic idea is just: `"field`: some value` does:
    /// - If the value does not start with `$`, then it is a color and we return it
    /// - If the value starts with `$` then it is a variable
    ///   - Look it up in the current theme
    ///   - If not found, look it up in the default theme
    ///   - If not found, return `Color::HOT_PINK` as a fallback
    ///
    /// Note that this applies even if the default theme colors have a variable.  
    /// This allows the default theme to have, for example, a `$uibg` variable that the current
    /// them can override so that if there's ever a new ui element using that variable, the theme
    /// does not have to be updated.
    pub fn resolve(&self, default: Option<&ThemeBaseConfig>) -> ThemeBaseColor {
        let default = default.cloned().unwrap_or_default();

        let mut base = ThemeBaseColor(HashMap::new());

        // We resolve all the variables to their values
        for (key, value) in self.0.iter() {
            match self.resolve_variable(&default, key, value, 0) {
                Ok(Some(color)) => {
                    let color = Color::from_str(color)
                        .unwrap_or_else(|_| {
                            tracing::warn!(
                                "Failed to parse color theme variable for ({key}: {value})"
                            );
                            css::HOT_PINK
                        });
                    base.0.insert(key.to_string(), color);
                }
                Ok(None) => {
                    tracing::warn!(
                        "Failed to resolve color theme variable for ({key}: {value})"
                    );
                }
                Err(err) => {
                    tracing::error!(
                        "Failed to resolve color theme variable ({key}: {value}): {err}"
                    );
                }
            }
        }

        base
    }

    fn resolve_variable<'a>(
        &'a self,
        defaults: &'a ThemeBaseConfig,
        key: &str,
        value: &'a str,
        i: usize,
    ) -> Result<Option<&'a str>, LoadThemeError> {
        let Some(value) = value.strip_prefix('$') else {
            return Ok(Some(value));
        };

        if i > THEME_RECURSION_LIMIT {
            return Err(LoadThemeError::RecursionLimitReached {
                variable_name: key.to_string(),
            });
        }

        let target =
            self.get(value)
                .or_else(|| defaults.get(value))
                .ok_or_else(|| LoadThemeError::VariableNotFound {
                    variable_name: key.to_string(),
                })?;

        self.resolve_variable(defaults, value, target, i + 1)
    }

    // Note: this returns an `&String` just to make it consistent with hashmap lookups that are
    // also used via ui/syntax
    pub fn get(&self, name: &str) -> Option<&String> {
        self.0.get(name)
    }

    pub fn key_values(&self) -> BTreeMap<String, String> {
        self.0.clone()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]#[serde(rename_all = "kebab-case", default)]pub struct ColorThemeConfig {
    #[serde(skip)]
    pub path: PathBuf,
    pub name: String,
    pub high_contrast: Option<bool>,
    pub base: ThemeBaseConfig,
    pub syntax: BTreeMap<String, String>,
    pub ui: BTreeMap<String, String>,
    /// 背景配置
    pub background: Option<ThemeBackgroundConfig>,
    /// 区域级颜色配置
    pub regions: Option<ThemeRegionColors>,
}

/// 主题背景类型
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub enum ThemeBackgroundType {
    #[default]
    #[serde(rename = "solid")]
    Solid,
    #[serde(rename = "image")]
    Image,
}

/// 主题背景配置
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ThemeBackgroundConfig {
    /// 背景类型
    pub r#type: ThemeBackgroundType,
    /// 背景颜色（纯色背景时使用）
    pub color: Option<String>,
    /// 背景图片路径（图片背景时使用）
    pub image_path: Option<String>,
    /// 图片透明度
    pub opacity: Option<f32>,
}

/// 区域级颜色配置
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ThemeRegionColors {
    /// 编辑器区域
    pub editor: BTreeMap<String, String>,
    /// 面板区域
    pub panel: BTreeMap<String, String>,
    /// 侧边栏区域
    pub sidebar: BTreeMap<String, String>,
    /// 状态栏区域
    pub statusbar: BTreeMap<String, String>,
    /// 标题栏区域
    pub titlebar: BTreeMap<String, String>,
    /// 对话框区域
    pub dialog: BTreeMap<String, String>,
}

impl ColorThemeConfig {
    fn resolve_color(
        colors: &BTreeMap<String, String>,
        base: &ThemeBaseColor,
        default: Option<&HashMap<String, Color>>,
    ) -> HashMap<String, Color> {
        colors
            .iter()
            .map(|(name, hex)| {
                let color = if let Some(stripped) = hex.strip_prefix('$') {
                    base.get(stripped)
                } else {
                    Color::from_str(hex).ok()
                };

                let color = color
                    .or_else(|| {
                        default.and_then(|default| default.get(name).cloned())
                    })
                    .unwrap_or(Color::from_rgb8(0, 0, 0));

                (name.to_string(), color)
            })
            .collect()
    }

    pub(super) fn resolve_ui_color(
        &self,
        base: &ThemeBaseColor,
        default: Option<&HashMap<String, Color>>,
    ) -> HashMap<String, Color> {
        let mut ui_colors = Self::resolve_color(&self.ui, base, default);
        
        // 应用区域级颜色配置
        if let Some(regions) = &self.regions {
            // 合并编辑器区域颜色
            for (key, value) in &regions.editor {
                let full_key = format!("editor.{}", key);
                ui_colors.insert(full_key, Self::resolve_single_color(value, base, default));
            }
            
            // 合并面板区域颜色
            for (key, value) in &regions.panel {
                let full_key = format!("panel.{}", key);
                ui_colors.insert(full_key, Self::resolve_single_color(value, base, default));
            }
            
            // 合并侧边栏区域颜色
            for (key, value) in &regions.sidebar {
                let full_key = format!("sidebar.{}", key);
                ui_colors.insert(full_key, Self::resolve_single_color(value, base, default));
            }
            
            // 合并状态栏区域颜色
            for (key, value) in &regions.statusbar {
                let full_key = format!("statusbar.{}", key);
                ui_colors.insert(full_key, Self::resolve_single_color(value, base, default));
            }
            
            // 合并标题栏区域颜色
            for (key, value) in &regions.titlebar {
                let full_key = format!("titlebar.{}", key);
                ui_colors.insert(full_key, Self::resolve_single_color(value, base, default));
            }
            
            // 合并对话框区域颜色
            for (key, value) in &regions.dialog {
                let full_key = format!("dialog.{}", key);
                ui_colors.insert(full_key, Self::resolve_single_color(value, base, default));
            }
        }
        
        ui_colors
    }
    
    fn resolve_single_color(
        value: &str,
        base: &ThemeBaseColor,
        default: Option<&HashMap<String, Color>>,
    ) -> Color {
        if let Some(stripped) = value.strip_prefix('$') {
            base.get(stripped)
        } else {
            Color::from_str(value).ok()
        }
        .or_else(|| default.and_then(|d| d.get(value).cloned()))
        .unwrap_or(Color::from_rgb8(0, 0, 0))
    }

    pub(super) fn resolve_syntax_color(
        &self,
        base: &ThemeBaseColor,
        default: Option<&HashMap<String, Color>>,
    ) -> HashMap<String, Color> {
        Self::resolve_color(&self.syntax, base, default)
    }
}

#[cfg(test)]
mod tests {
    use config::Config;
    use floem::{peniko::Color, prelude::palette::css};

    use crate::{config::LapceConfig, workspace::LapceWorkspace};

    #[test]
    fn test_resolve() {
        // Mimicking load
        let workspace = LapceWorkspace::default();

        let config = LapceConfig::merge_config(&workspace, None, None);
        let mut lapce_config: LapceConfig = config.try_deserialize().unwrap();

        let test_theme_str = r##"
[color-theme]
name = "test"
color-preference = "dark"

[ui]

[color-theme.base]
"blah" = "#ff00ff"
"text" = "#000000"

[color-theme.syntax]

[color-theme.ui]
"lapce.error" = "#ffffff"
"editor.background" = "$blah"
"##;
        println!("Test theme: {test_theme_str}");
        let test_theme_cfg = Config::builder()
            .add_source(config::File::from_str(
                test_theme_str,
                config::FileFormat::Toml,
            ))
            .build()
            .unwrap();

        lapce_config.available_color_themes =
            [("test".to_string(), ("test".to_string(), test_theme_cfg))]
                .into_iter()
                .collect();
        // lapce_config.available_icon_themes = Some(vec![]);
        lapce_config.core.color_theme = "test".to_string();

        lapce_config.resolve_theme(&workspace);

        println!("Hot Pink: {:?}", css::HOT_PINK);
        // test basic override
        assert_eq!(
            lapce_config.color("lapce.error"),
            Color::WHITE,
            "Failed to get basic theme override"
        );
        // test that it falls through to the dark theme for unspecified color
        assert_eq!(
            lapce_config.color("lapce.warn"),
            Color::from_rgb8(0xE5, 0xC0, 0x7B),
            "Failed to get from fallback dark theme"
        ); // $yellow
        // test that our custom variable worked
        assert_eq!(
            lapce_config.color("editor.background"),
            Color::from_rgb8(0xFF, 0x00, 0xFF),
            "Failed to get from custom variable"
        );
        // test that for text it now uses our redeclared variable
        assert_eq!(
            lapce_config.color("editor.foreground"),
            Color::BLACK,
            "Failed to get from custom variable circle back around"
        );

        // don't bother filling color/icon theme list
        // don't bother with wrap style list
        // don't bother with terminal colors
    }
}
