use std::{collections::HashMap, path::PathBuf, time::SystemTime};
use floem::peniko::Color;
use serde::{Deserialize, Serialize};
use crate::config::{ColorThemeConfig, LapceConfig};
use crate::command::InternalCommand;

/// 主题背景类型
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ThemeBackgroundType {
    /// 纯色背景
    #[serde(rename = "solid")]
    Solid,
    /// 图片背景
    #[serde(rename = "image")]
    Image,
}

/// 主题背景配置
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ThemeBackgroundConfig {
    /// 背景类型
    pub r#type: ThemeBackgroundType,
    /// 背景颜色（纯色背景时使用）
    pub color: Option<String>,
    /// 背景图片路径（图片背景时使用）
    pub image_path: Option<PathBuf>,
    /// 图片透明度
    pub opacity: Option<f32>,
}

/// 区域级颜色配置
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ThemeRegionColors {
    /// 编辑器区域
    pub editor: HashMap<String, String>,
    /// 面板区域
    pub panel: HashMap<String, String>,
    /// 侧边栏区域
    pub sidebar: HashMap<String, String>,
    /// 状态栏区域
    pub statusbar: HashMap<String, String>,
    /// 标题栏区域
    pub titlebar: HashMap<String, String>,
    /// 对话框区域
    pub dialog: HashMap<String, String>,
}

/// 用户活动指标
#[derive(Debug, Clone)]
pub struct UserActivity {
    /// 键盘输入速度 (字符/分钟)
    pub typing_speed: u32,
    /// 光标移动频率 (次/分钟)
    pub cursor_movement: u32,
    /// 文件导航频率 (次/分钟)
    pub file_navigation: u32,
    /// 终端使用频率 (次/分钟)
    pub terminal_usage: u32,
    /// 代码编辑频率 (次/分钟)
    pub code_editing: u32,
    /// 最后活动时间
    pub last_activity_time: SystemTime,
}

impl Default for UserActivity {
    fn default() -> Self {
        Self {
            typing_speed: 0,
            cursor_movement: 0,
            file_navigation: 0,
            terminal_usage: 0,
            code_editing: 0,
            last_activity_time: SystemTime::now(),
        }
    }
}

/// 心情状态
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum MoodState {
    #[serde(rename = "happy")]
    Happy,
    #[serde(rename = "calm")]
    Calm,
    #[serde(rename = "focused")]
    Focused,
    #[serde(rename = "relaxed")]
    Relaxed,
    #[serde(rename = "creative")]
    Creative,
    #[serde(rename = "default")]
    Default,
}

/// 心情主题匹配规则
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MoodThemeRule {
    /// 心情状态
    pub mood: MoodState,
    /// 匹配的主题名称
    pub theme_name: String,
    /// 匹配权重
    pub weight: u32,
}

/// 自定义主题方案
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CustomTheme {
    /// 主题名称
    pub name: String,
    /// 基础主题
    pub base_theme: String,
    /// 区域级颜色覆盖
    pub region_colors: ThemeRegionColors,
    /// 背景配置
    pub background: Option<ThemeBackgroundConfig>,
    /// 创建时间
    pub created_at: Option<String>,
    /// 更新时间
    pub updated_at: Option<String>,
}

/// 主题显示系统管理器
pub struct ThemeManager {
    /// 当前配置
    config: LapceConfig,
    /// 自定义主题列表
    custom_themes: Vec<CustomTheme>,
    /// 心情检测历史
    mood_history: Vec<MoodState>,
    /// 自动主题切换开关
    auto_theme_switch: bool,
    /// 心情主题匹配规则
    mood_rules: Vec<MoodThemeRule>,
    /// 用户活动指标
    user_activity: UserActivity,
    /// 活动计数
    activity_counts: HashMap<String, u32>,
    /// 上次检测时间
    last_detection_time: SystemTime,
}

impl ThemeManager {
    /// 创建新的主题管理器
    pub fn new(config: LapceConfig) -> Self {
        Self {
            config,
            custom_themes: Vec::new(),
            mood_history: Vec::new(),
            auto_theme_switch: false,
            mood_rules: Vec::new(),
            user_activity: UserActivity::default(),
            activity_counts: HashMap::new(),
            last_detection_time: SystemTime::now(),
        }
    }

    /// 加载自定义主题
    pub fn load_custom_themes(&mut self) {
        // TODO: 从文件加载自定义主题
    }

    /// 保存自定义主题
    pub fn save_custom_theme(&self, theme: &CustomTheme) {
        // TODO: 保存自定义主题到文件
    }

    /// 删除自定义主题
    pub fn delete_custom_theme(&mut self, theme_name: &str) {
        self.custom_themes.retain(|t| t.name != theme_name);
    }

    /// 处理用户活动
    pub fn handle_user_activity(&mut self, command: &InternalCommand) {
        // 更新活动计数
        match command {
            InternalCommand::OpenFile { .. } |
            InternalCommand::OpenAndConfirmedFile { .. } |
            InternalCommand::OpenFileInNewTab { .. } |
            InternalCommand::GoToLocation { .. } |
            InternalCommand::JumpToLocation { .. } => {
                *self.activity_counts.entry("file_navigation".to_string()).or_insert(0) += 1;
            }
            InternalCommand::NewTerminal { .. } |
            InternalCommand::SplitTerminal { .. } |
            InternalCommand::SplitTerminalPrevious { .. } |
            InternalCommand::SplitTerminalNext { .. } |
            InternalCommand::SplitTerminalExchange { .. } => {
                *self.activity_counts.entry("terminal_usage".to_string()).or_insert(0) += 1;
            }
            InternalCommand::ShowCodeActions { .. } |
            InternalCommand::RunCodeAction { .. } |
            InternalCommand::ApplyWorkspaceEdit { .. } |
            InternalCommand::StartRename { .. } => {
                *self.activity_counts.entry("code_editing".to_string()).or_insert(0) += 1;
            }
            // 其他活动类型...
            _ => {}
        }

        // 更新最后活动时间
        self.user_activity.last_activity_time = SystemTime::now();
    }

    /// 计算活动指标
    pub fn calculate_activity_metrics(&mut self) {
        // 计算时间差（分钟）
        let time_diff = self.last_detection_time.elapsed().unwrap_or_default().as_secs() / 60;
        if time_diff == 0 {
            return;
        }

        // 计算各项活动指标
        self.user_activity.file_navigation = *self.activity_counts.get("file_navigation").unwrap_or(&0) / time_diff as u32;
        self.user_activity.terminal_usage = *self.activity_counts.get("terminal_usage").unwrap_or(&0) / time_diff as u32;
        self.user_activity.code_editing = *self.activity_counts.get("code_editing").unwrap_or(&0) / time_diff as u32;

        // 重置计数和时间
        self.activity_counts.clear();
        self.last_detection_time = SystemTime::now();
    }

    /// 获取当前心情状态
    pub fn detect_mood(&self) -> MoodState {
        // 基于活动指标检测心情
        let activity = &self.user_activity;

        // 简单的心情检测逻辑示例
        if activity.code_editing > 50 && activity.cursor_movement > 100 {
            return MoodState::Focused;
        }

        if activity.file_navigation > 20 {
            return MoodState::Creative;
        }

        if activity.terminal_usage > 10 {
            return MoodState::Relaxed;
        }

        // 默认心情
        MoodState::Default
    }

    /// 根据心情自动切换主题
    pub fn auto_switch_theme(&mut self) {
        if !self.auto_theme_switch {
            return;
        }

        // 计算活动指标
        self.calculate_activity_metrics();

        let current_mood = self.detect_mood();

        // 根据心情匹配最佳主题
        let mut best_theme = None;
        let mut highest_weight = 0;

        for rule in &self.mood_rules {
            if rule.mood == current_mood && rule.weight > highest_weight {
                highest_weight = rule.weight;
                best_theme = Some(rule.theme_name.clone());
            }
        }

        if let Some(theme_name) = best_theme {
            // 切换到匹配的主题
            self.config.set_color_theme(&self.config.workspace, &theme_name);
        }
    }

    /// 组合主题元素创建新主题
    pub fn combine_themes(
        &self,
        name: &str,
        base_theme: &str,
        region_colors: ThemeRegionColors,
        background: Option<ThemeBackgroundConfig>,
    ) -> CustomTheme {
        CustomTheme {
            name: name.to_string(),
            base_theme: base_theme.to_string(),
            region_colors,
            background,
            created_at: Some(chrono::Local::now().to_rfc3339()),
            updated_at: Some(chrono::Local::now().to_rfc3339()),
        }
    }

    /// 应用区域级颜色配置到当前主题
    pub fn apply_region_colors(&mut self, region_colors: &ThemeRegionColors) {
        // TODO: 应用区域级颜色配置
    }

    /// 切换背景类型
    pub fn switch_background_type(&mut self, background_type: ThemeBackgroundType) {
        // TODO: 切换背景类型
    }

    /// 设置背景图片
    pub fn set_background_image(&mut self, image_path: PathBuf, opacity: f32) {
        // TODO: 设置背景图片
    }

    /// 设置背景颜色
    pub fn set_background_color(&mut self, color: Color) {
        // TODO: 设置背景颜色
    }

    /// 获取实时预览配置
    pub fn get_preview_config(&self) -> LapceConfig {
        // TODO: 生成实时预览配置
        self.config.clone()
    }
}