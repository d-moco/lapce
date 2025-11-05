use std::{collections::HashMap, path::PathBuf, fs::File, io::Write};

use floem::peniko::Color;
use serde::{Deserialize, Serialize};

use crate::{config::{LapceConfig, color_theme::{ColorThemeConfig, ThemeBackgroundConfig, ThemeRegionColors}}, workspace::LapceWorkspace};

/// 心情状态枚举
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub enum MoodState {
    #[serde(rename = "happy")]
    Happy,
    #[serde(rename = "calm")]
    Calm,
    #[serde(rename = "focused")]
    Focused,
    #[serde(rename = "relaxed")]
    Relaxed,
    #[serde(rename = "energetic")]
    Energetic,
    #[serde(rename = "neutral")]
    Neutral,
}

/// 心情主题映射
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct MoodThemeMapping {
    pub happy: Option<String>,
    pub calm: Option<String>,
    pub focused: Option<String>,
    pub relaxed: Option<String>,
    pub energetic: Option<String>,
    pub neutral: Option<String>,
}

/// 主题管理器
#[derive(Debug, Clone)]
pub struct ThemeManager {
    /// 所有可用的颜色主题
    pub color_themes: HashMap<String, ColorThemeConfig>,
    /// 当前活动的颜色主题名称
    pub active_color_theme: String,
    /// 心情状态到主题的映射
    pub mood_mapping: MoodThemeMapping,
    /// 当前心情状态
    pub current_mood: MoodState,
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self {
            color_themes: HashMap::new(),
            active_color_theme: "Lapce Dark".to_string(),
            mood_mapping: MoodThemeMapping::default(),
            current_mood: MoodState::Neutral,
        }
    }
}

impl ThemeManager {
    /// 创建新的主题管理器
    pub fn new() -> Self {
        Self::default()
    }
    
    /// 加载所有可用主题
    pub fn load_themes(&mut self, config: &LapceConfig, workspace: &LapceWorkspace) {
        // 加载内置主题
        self.load_builtin_themes();
        
        // 加载用户自定义主题
        self.load_user_themes();
    }
    
    /// 加载内置主题
    fn load_builtin_themes(&mut self) {
        // 内置主题会自动被LapceConfig加载，这里不需要额外处理
    }
    
    /// 加载用户自定义主题
    fn load_user_themes(&mut self) {
        // 从用户主题目录加载主题
        if let Some(themes_dir) = crate::directory::Directory::themes_directory() {
            if let Ok(entries) = std::fs::read_dir(themes_dir) {
                for entry in entries {
                    if let Ok(entry) = entry {
                        let path = entry.path();
                        if path.is_file() && path.extension().map_or(false, |ext| ext == "toml") {
                            if let Ok(config) = std::fs::read_to_string(&path) {
                                if let Ok(theme_config) = toml::from_str::<ColorThemeConfig>(&config) {
                                    let theme_name = theme_config.name.to_lowercase();
                                    self.color_themes.insert(theme_name, theme_config);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    
    /// 切换主题
    pub fn switch_theme(&mut self, theme_name: &str, config: &mut LapceConfig, workspace: &LapceWorkspace) {
        self.active_color_theme = theme_name.to_string();
        config.set_color_theme(workspace, theme_name);
    }
    
    /// 保存自定义主题
    pub fn save_custom_theme(&self, theme_config: &ColorThemeConfig) -> Result<(), std::io::Error> {
        if let Some(themes_dir) = crate::directory::Directory::themes_directory() {
            let theme_path = themes_dir.join(format!("{}.toml", theme_config.name.to_lowercase()));
            let mut file = File::create(theme_path)?;
            let theme_content = toml::to_string_pretty(theme_config)?;
            file.write_all(theme_content.as_bytes())?;
            Ok(())
        } else {
            Err(std::io::Error::new(std::io::ErrorKind::NotFound, "Themes directory not found"))
        }
    }
    
    /// 创建新的自定义主题
    pub fn create_custom_theme(
        &self,
        name: &str,
        background: Option<ThemeBackgroundConfig>,
        regions: Option<ThemeRegionColors>,
        base_colors: Option<HashMap<String, String>>,
        syntax_colors: Option<HashMap<String, String>>,
        ui_colors: Option<HashMap<String, String>>,
    ) -> ColorThemeConfig {
        let mut theme_config = ColorThemeConfig::default();
        theme_config.name = name.to_string();
        theme_config.background = background;
        theme_config.regions = regions;
        
        // 如果提供了基础颜色，则使用它们
        if let Some(base) = base_colors {
            theme_config.base.0 = base.into_iter().collect();
        }
        
        // 如果提供了语法颜色，则使用它们
        if let Some(syntax) = syntax_colors {
            theme_config.syntax = syntax.into_iter().collect();
        }
        
        // 如果提供了UI颜色，则使用它们
        if let Some(ui) = ui_colors {
            theme_config.ui = ui.into_iter().collect();
        }
        
        theme_config
    }
    
    /// 检测用户心情（简化实现，实际可以集成AI情绪识别）
    pub fn detect_mood(&mut self) -> MoodState {
        // 这里使用随机模拟心情检测
        // 实际实现中可以集成摄像头、麦克风等传感器进行情绪识别
        let moods = [
            MoodState::Happy,
            MoodState::Calm,
            MoodState::Focused,
            MoodState::Relaxed,
            MoodState::Energetic,
            MoodState::Neutral,
        ];
        
        let random_index = rand::random::<usize>() % moods.len();
        self.current_mood = moods[random_index].clone();
        self.current_mood.clone()
    }
    
    /// 根据心情自动切换主题
    pub fn auto_switch_theme_by_mood(&mut self, config: &mut LapceConfig, workspace: &LapceWorkspace) {
        let detected_mood = self.detect_mood();
        
        // 根据心情映射切换主题
        let theme_name = match detected_mood {
            MoodState::Happy => self.mood_mapping.happy.as_ref(),
            MoodState::Calm => self.mood_mapping.calm.as_ref(),
            MoodState::Focused => self.mood_mapping.focused.as_ref(),
            MoodState::Relaxed => self.mood_mapping.relaxed.as_ref(),
            MoodState::Energetic => self.mood_mapping.energetic.as_ref(),
            MoodState::Neutral => self.mood_mapping.neutral.as_ref(),
        };
        
        if let Some(theme_name) = theme_name {
            self.switch_theme(theme_name, config, workspace);
        }
    }
    
    /// 设置心情主题映射
    pub fn set_mood_mapping(&mut self, mapping: MoodThemeMapping) {
        self.mood_mapping = mapping;
    }
    
    /// 获取当前主题配置
    pub fn current_theme_config(&self) -> Option<&ColorThemeConfig> {
        self.color_themes.get(&self.active_color_theme.to_lowercase())
    }
}