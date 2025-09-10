//! 设计点：
//! - 每条命令对应 1~N 条正则（形态多就多条），用“命名分组”抽参数；
//! - 通过 post_validate 做数值范围/枚举等二次校验；
//! - 统一 render 成规范化命令字符串；
//! - 安全闸：黑名单/危险命令提前拦截；
//! - 后续可以继续扩展更多命令与别名规范化表。

use once_cell::sync::Lazy;
use regex::Regex;
use thiserror::Error;

/// 你可以在这里集中开关危险/禁止命令
static FORBIDDEN: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)^/stop\b").unwrap(),
        Regex::new(r"(?i)^/save-?off\b").unwrap(),
    ]
});

static DANGEROUS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)^/op\b").unwrap(),
        Regex::new(r"(?i)^/ban\b").unwrap(),
    ]
});

/// 工具：玩家/选择器、坐标、物品等子模式
mod pat {
    pub const SELECTOR: &str = r"@[spea](?:\[[^\]]*\])?|[A-Za-z0-9_]{1,16}";
    pub const COORD: &str = r"(?:~?-?\d+(?:\.\d+)?|\^?-?\d+(?:\.\d+)?)";
    pub const ITEM: &str = r"[a-z0-9_]+";
}

/// 可解析的命令枚举（先放最常用几类；你可以持续扩展）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Give { player: String, item: String, amount: u32 },
    TpToCoords { player: String, x: String, y: String, z: String },
    TpToTarget { player: String, target: String },
    Gamemode { mode: GameMode, player: String },
    GameruleBool { rule: GameRuleBool, value: bool },
    GameruleInt { rule: GameRuleInt, value: u32 },
    Effect {
        player: String,
        effect: String,
        duration: u32,
        amplifier: Option<u32>,
        hide: Option<String>,
    },
    Xp { amount: i32, player: Option<String> },
    TimeSet { value: TimeValue },
    Weather { ty: WeatherType, duration: Option<u32> },
    Whitelist { op: WhiteOp, player: Option<String> },
    Ban { player: String },
    Pardon { player: String },
    Kick { player: String, reason: Option<String> },
    Setblock { x: String, y: String, z: String, block: String },
    Fill {
        x1: String, y1: String, z1: String,
        x2: String, y2: String, z2: String,
        block: String
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameMode { Survival, Creative, Adventure, Spectator }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameRuleBool {
    KeepInventory, DoMobSpawning, DoDaylightCycle, DoWeatherCycle, ShowCoordinates
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameRuleInt { RandomTickSpeed }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeValue { Day, Night, Ticks(u32) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeatherType { Clear, Rain, Thunder }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhiteOp { Add, Remove, List, On, Off, Reload }

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("forbidden command")]
    Forbidden,
    #[error("dangerous command requires approval")]
    Dangerous,
    #[error("not a command")]
    NotCommand,
    #[error("no regex matched")]
    NoMatch,
    #[error("amount out of range")]
    AmountOutOfRange,
    #[error("invalid value")]
    InvalidValue,
}

/// 入口函数：解析 + 校验 + 结构化
pub fn parse_command(raw: &str) -> Result<Command, ParseError> {
    let s = raw.trim();
    if !s.starts_with('/') { return Err(ParseError::NotCommand); }

    if FORBIDDEN.iter().any(|rx| rx.is_match(s)) {
        return Err(ParseError::Forbidden);
    }
    // 你可以在此改成返回 Dangerous，以便走审批流
    if DANGEROUS.iter().any(|rx| rx.is_match(s)) {
        return Err(ParseError::Dangerous);
    }

    // 逐条尝试命令正则
    if let Some(cmd) = try_give(s)? { return Ok(cmd); }
    if let Some(cmd) = try_tp_coords(s) { return Ok(cmd); }
    if let Some(cmd) = try_tp_target(s) { return Ok(cmd); }
    if let Some(cmd) = try_gamemode(s)? { return Ok(cmd); }
    if let Some(cmd) = try_gamerule_bool(s)? { return Ok(cmd); }
    if let Some(cmd) = try_gamerule_int(s)? { return Ok(cmd); }
    if let Some(cmd) = try_effect(s)? { return Ok(cmd); }
    if let Some(cmd) = try_xp(s)? { return Ok(cmd); }
    if let Some(cmd) = try_time(s)? { return Ok(cmd); }
    if let Some(cmd) = try_weather(s)? { return Ok(cmd); }
    if let Some(cmd) = try_whitelist(s)? { return Ok(cmd); }
    if let Some(cmd) = try_ban(s) { return Ok(cmd); }
    if let Some(cmd) = try_pardon(s) { return Ok(cmd); }
    if let Some(cmd) = try_kick(s) { return Ok(cmd); }
    if let Some(cmd) = try_setblock(s) { return Ok(cmd); }
    if let Some(cmd) = try_fill(s) { return Ok(cmd); }

    Err(ParseError::NoMatch)
}

/// 规范化渲染：把结构化命令还原为**标准**命令字符串
pub fn render_command(cmd: &Command) -> String {
    match cmd {
        Command::Give { player, item, amount } => {
            if *amount == 1 {
                format!("/give {} {}", player, item)
            } else {
                format!("/give {} {} {}", player, item, amount)
            }
        }
        Command::TpToCoords { player, x, y, z } =>
            format!("/tp {} {} {} {}", player, x, y, z),
        Command::TpToTarget { player, target } =>
            format!("/tp {} {}", player, target),
        Command::Gamemode { mode, player } =>
            format!("/gamemode {} {}", render_mode(mode), player),
        Command::GameruleBool { rule, value } =>
            format!("/gamerule {} {}", render_rule_bool(rule), render_bool(*value)),
        Command::GameruleInt { rule, value } =>
            format!("/gamerule {} {}", render_rule_int(rule), value),
        Command::Effect { player, effect, duration, amplifier, hide } => {
            let mut s = format!("/effect {} {} {}", player, effect, duration);
            if let Some(a) = amplifier { s.push_str(&format!(" {}", a)); }
            if let Some(h) = hide { s.push_str(&format!(" {}", h)); }
            s
        }
        Command::Xp { amount, player } => {
            if let Some(p) = player {
                format!("/xp {} {}", amount, p)
            } else {
                format!("/xp {}", amount)
            }
        }
        Command::TimeSet { value } => match value {
            TimeValue::Day => "/time set day".into(),
            TimeValue::Night => "/time set night".into(),
            TimeValue::Ticks(t) => format!("/time set {}", t),
        },
        Command::Weather { ty, duration } => {
            if let Some(d) = duration {
                format!("/weather {} {}", render_weather(ty), d)
            } else {
                format!("/weather {}", render_weather(ty))
            }
        }
        Command::Whitelist { op, player } => {
            match (op, player) {
                (WhiteOp::Add, Some(p)) => format!("/whitelist add {}", p),
                (WhiteOp::Remove, Some(p)) => format!("/whitelist remove {}", p),
                (WhiteOp::List, _) => "/whitelist list".into(),
                (WhiteOp::On, _) => "/whitelist on".into(),
                (WhiteOp::Off, _) => "/whitelist off".into(),
                (WhiteOp::Reload, _) => "/whitelist reload".into(),
                _ => "/whitelist list".into()
            }
        }
        Command::Ban { player } => format!("/ban {}", player),
        Command::Pardon { player } => format!("/pardon {}", player),
        Command::Kick { player, reason } => {
            if let Some(r) = reason {
                format!("/kick {} {}", player, r)
            } else {
                format!("/kick {}", player)
            }
        }
        Command::Setblock { x, y, z, block } =>
            format!("/setblock {} {} {} {}", x, y, z, block),
        Command::Fill { x1, y1, z1, x2, y2, z2, block } =>
            format!("/fill {} {} {} {} {} {} {}", x1, y1, z1, x2, y2, z2, block),
    }
}

fn render_mode(m: &GameMode) -> &'static str {
    match m {
        GameMode::Survival => "survival",
        GameMode::Creative => "creative",
        GameMode::Adventure => "adventure",
        GameMode::Spectator => "spectator",
    }
}
fn render_rule_bool(r: &GameRuleBool) -> &'static str {
    match r {
        GameRuleBool::KeepInventory => "keepInventory",
        GameRuleBool::DoMobSpawning => "doMobSpawning",
        GameRuleBool::DoDaylightCycle => "doDaylightCycle",
        GameRuleBool::DoWeatherCycle => "doWeatherCycle",
        GameRuleBool::ShowCoordinates => "showCoordinates",
    }
}
fn render_rule_int(r: &GameRuleInt) -> &'static str {
    match r {
        GameRuleInt::RandomTickSpeed => "randomTickSpeed",
    }
}
fn render_bool(b: bool) -> &'static str { if b { "true" } else { "false" } }
fn render_weather(w: &WeatherType) -> &'static str {
    match w { WeatherType::Clear=>"clear", WeatherType::Rain=>"rain", WeatherType::Thunder=>"thunder" }
}

/// —— 规范化/别名 ——
/// 你可以把中文口语/缩写映射为标准枚举，以便 LLM 产物先过一层 normalize 再匹配最终正则。
fn normalize_mode(s: &str) -> Option<GameMode> {
    match s.to_ascii_lowercase().as_str() {
        "survival" | "生存" | "s" => Some(GameMode::Survival),
        "creative" | "创造" | "c" => Some(GameMode::Creative),
        "adventure" | "冒险" | "a" => Some(GameMode::Adventure),
        "spectator" | "旁观" | "sp" => Some(GameMode::Spectator),
        _ => None,
    }
}
fn normalize_weather(s: &str) -> Option<WeatherType> {
    match s.to_ascii_lowercase().as_str() {
        "clear" | "晴" | "放晴" => Some(WeatherType::Clear),
        "rain"  | "雨" => Some(WeatherType::Rain),
        "thunder" | "雷雨" => Some(WeatherType::Thunder),
        _ => None,
    }
}
fn normalize_bool(s: &str) -> Option<bool> {
    match s.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Some(true),
        "false" | "0" | "off" | "no" => Some(false),
        _ => None,
    }
}

/// —— 正则匹配实现 ——
/// 说明：多形态就多条正则，命中即解析；复杂校验放在 post 阶段。

fn try_give(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/give\s+(?P<player>{sel})\s+(?P<item>{item})(?:\s+(?P<amount>\d{{1,3}}))?\s*$",
            sel = pat::SELECTOR, item = pat::ITEM
        )).unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let player = caps.name("player").unwrap().as_str().to_string();
        let item = caps.name("item").unwrap().as_str().to_string();
        let amount = caps.name("amount").map(|m| m.as_str().parse::<u32>().unwrap_or(1)).unwrap_or(1);
        if !(1..=64).contains(&amount) { return Err(ParseError::AmountOutOfRange); }
        return Ok(Some(Command::Give { player, item, amount }));
    }
    Ok(None)
}

fn try_tp_coords(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/tp\s+(?P<player>{sel})\s+(?P<x>{c})\s+(?P<y>{c})\s+(?P<z>{c})\s*$",
            sel = pat::SELECTOR, c = pat::COORD
        )).unwrap()
    });
    RE.captures(s).map(|caps| {
        Command::TpToCoords {
            player: caps.name("player").unwrap().as_str().to_string(),
            x: caps.name("x").unwrap().as_str().to_string(),
            y: caps.name("y").unwrap().as_str().to_string(),
            z: caps.name("z").unwrap().as_str().to_string(),
        }
    })
}

fn try_tp_target(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/tp\s+(?P<player>{sel})\s+(?P<target>{sel})\s*$",
            sel = pat::SELECTOR
        )).unwrap()
    });
    RE.captures(s).map(|caps| {
        Command::TpToTarget {
            player: caps.name("player").unwrap().as_str().to_string(),
            target: caps.name("target").unwrap().as_str().to_string(),
        }
    })
}

fn try_gamemode(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/gamemode\s+(?P<mode>[a-z_]+)\s+(?P<player>{sel})\s*$",
            sel = pat::SELECTOR
        )).unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let player = caps.name("player").unwrap().as_str().to_string();
        let raw = caps.name("mode").unwrap().as_str();
        let Some(mode) = normalize_mode(raw) else { return Err(ParseError::InvalidValue); };
        return Ok(Some(Command::Gamemode { mode, player }));
    }
    Ok(None)
}

fn try_gamerule_bool(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/gamerule\s+(?P<rule>keepInventory|doMobSpawning|doDaylightCycle|doWeatherCycle|showCoordinates)\s+(?P<value>[a-z0-9]+)\s*$").unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let rule = match &caps["rule"] {
            "keepInventory" => GameRuleBool::KeepInventory,
            "doMobSpawning" => GameRuleBool::DoMobSpawning,
            "doDaylightCycle" => GameRuleBool::DoDaylightCycle,
            "doWeatherCycle" => GameRuleBool::DoWeatherCycle,
            "showCoordinates" => GameRuleBool::ShowCoordinates,
            _ => return Err(ParseError::InvalidValue),
        };
        let raw = &caps["value"];
        let Some(value) = normalize_bool(raw) else { return Err(ParseError::InvalidValue); };
        return Ok(Some(Command::GameruleBool { rule, value }));
    }
    Ok(None)
}

fn try_gamerule_int(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/gamerule\s+(?P<rule>randomTickSpeed)\s+(?P<val>\d+)\s*$").unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let v: u32 = caps["val"].parse().unwrap_or(0);
        if v > 1000 { return Err(ParseError::InvalidValue); }
        return Ok(Some(Command::GameruleInt { rule: GameRuleInt::RandomTickSpeed, value: v }));
    }
    Ok(None)
}

fn try_effect(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/effect\s+(?P<player>{sel})\s+(?P<effect>[a-z0-9_]+)\s+(?P<duration>\d+)(?:\s+(?P<amplifier>\d+))?(?:\s+(?P<hide>\w+))?\s*$",
            sel = pat::SELECTOR
        )).unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let player = caps.name("player").unwrap().as_str().to_string();
        let effect = caps.name("effect").unwrap().as_str().to_string();
        let duration = caps.name("duration").unwrap().as_str().parse::<u32>().unwrap_or(1);
        let amplifier = caps.name("amplifier").map(|m| m.as_str().parse::<u32>().unwrap_or(1));
        let hide = caps.name("hide").map(|m| m.as_str().to_string());
        return Ok(Some(Command::Effect { player, effect, duration, amplifier, hide }));
    }
    Ok(None)
}

fn try_xp(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/xp\s+(?P<amount>-?\d+)(?:\s+(?P<player>{sel}))?\s*$",
            sel = pat::SELECTOR
        )).unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let amount = caps.name("amount").unwrap().as_str().parse::<i32>().unwrap_or(0);
        let player = caps.name("player").map(|m| m.as_str().to_string());
        return Ok(Some(Command::Xp { amount, player }));
    }
    Ok(None)
}

fn try_time(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/time\s+set\s+(?P<val>day|night|\d+)\s*$").unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let v = &caps["val"];
        let tv = match v.to_ascii_lowercase().as_str() {
            "day" => TimeValue::Day,
            "night" => TimeValue::Night,
            _ => TimeValue::Ticks(v.parse::<u32>().unwrap_or(0)),
        };
        return Ok(Some(Command::TimeSet { value: tv }));
    }
    Ok(None)
}

fn try_weather(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/weather\s+(?P<ty>[a-z]+)\s*(?P<duration>\d+)?\s*$").unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let Some(ty) = normalize_weather(&caps["ty"]) else { return Err(ParseError::InvalidValue); };
        let duration = caps.name("duration").map(|m| m.as_str().parse::<u32>().unwrap_or(0));
        return Ok(Some(Command::Weather { ty, duration }));
    }
    Ok(None)
}

fn try_whitelist(s: &str) -> Result<Option<Command>, ParseError> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/whitelist\s+(?P<op>add|remove|list|on|off|reload)(?:\s+(?P<player>[A-Za-z0-9_]{1,16}))?\s*$").unwrap()
    });
    if let Some(caps) = RE.captures(s) {
        let op = match &caps["op"].to_ascii_lowercase()[..] {
            "add" => WhiteOp::Add, "remove" => WhiteOp::Remove, "list" => WhiteOp::List,
            "on" => WhiteOp::On, "off" => WhiteOp::Off, "reload" => WhiteOp::Reload,
            _ => return Err(ParseError::InvalidValue),
        };
        let player = caps.name("player").map(|m| m.as_str().to_string());
        return Ok(Some(Command::Whitelist { op, player }));
    }
    Ok(None)
}

fn try_ban(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/ban\s+(?P<player>[A-Za-z0-9_]{1,16})\s*$").unwrap()
    });
    RE.captures(s).map(|caps| Command::Ban { player: caps["player"].to_string() })
}

fn try_pardon(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/pardon\s+(?P<player>[A-Za-z0-9_]{1,16})\s*$").unwrap()
    });
    RE.captures(s).map(|caps| Command::Pardon { player: caps["player"].to_string() })
}

fn try_kick(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^/kick\s+(?P<player>[A-Za-z0-9_]{1,16})(?:\s+(?P<reason>.+))?\s*$").unwrap()
    });
    RE.captures(s).map(|caps| {
        Command::Kick {
            player: caps["player"].to_string(),
            reason: caps.name("reason").map(|m| m.as_str().to_string())
        }
    })
}

fn try_setblock(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/setblock\s+(?P<x>{c})\s+(?P<y>{c})\s+(?P<z>{c})\s+(?P<block>{item})\s*$",
            c = pat::COORD, item = pat::ITEM
        )).unwrap()
    });
    RE.captures(s).map(|caps| {
        Command::Setblock {
            x: caps["x"].to_string(),
            y: caps["y"].to_string(),
            z: caps["z"].to_string(),
            block: caps["block"].to_string(),
        }
    })
}

fn try_fill(s: &str) -> Option<Command> {
    static RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(&format!(
            r"(?i)^/fill\s+(?P<x1>{c})\s+(?P<y1>{c})\s+(?P<z1>{c})\s+(?P<x2>{c})\s+(?P<y2>{c})\s+(?P<z2>{c})\s+(?P<block>{item})\s*$",
            c = pat::COORD, item = pat::ITEM
        )).unwrap()
    });
    RE.captures(s).map(|caps| {
        Command::Fill {
            x1: caps["x1"].to_string(), y1: caps["y1"].to_string(), z1: caps["z1"].to_string(),
            x2: caps["x2"].to_string(), y2: caps["y2"].to_string(), z2: caps["z2"].to_string(),
            block: caps["block"].to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn t_give_ok() {
        let c = parse_command("/give Steve diamond_pickaxe 1").unwrap();
        assert_eq!(render_command(&c), "/give Steve diamond_pickaxe");
    }

    #[test]
    fn t_give_default_amount() {
        let c = parse_command("/give @s diamond_sword").unwrap();
        assert_eq!(render_command(&c), "/give @s diamond_sword");
    }

    #[test]
    fn t_give_amount_one_normalizes() {
        // 明确给 1，渲染时也应省略，保持与基岩版常用写法一致
        let c = parse_command("/give @s diamond_sword 1").unwrap();
        assert_eq!(render_command(&c), "/give @s diamond_sword");
    }

    #[test]
    fn t_give_amount_not_one_kept() {
        // 非 1 的数量需要被保留
        let c = parse_command("/give @s diamond_sword 64").unwrap();
        assert_eq!(render_command(&c), "/give @s diamond_sword 64");
    }

    #[test]
    fn t_tp_coords_ok() {
        let c = parse_command("/tp @s 100 64 100").unwrap();
        assert_eq!(render_command(&c), "/tp @s 100 64 100");
    }

    #[test]
    fn t_tp_target_ok() {
        let c = parse_command("/tp Alex Steve").unwrap();
        assert_eq!(render_command(&c), "/tp Alex Steve");
    }

    #[test]
    fn t_gamerule_bool_ok() {
        let c = parse_command("/gamerule keepInventory true").unwrap();
        assert_eq!(render_command(&c), "/gamerule keepInventory true");
    }

    #[test]
    fn t_weather_ok() {
        let c = parse_command("/weather thunder 120").unwrap();
        assert_eq!(render_command(&c), "/weather thunder 120");
    }

    #[test]
    fn t_forbidden() {
        let e = parse_command("/stop").err().unwrap();
        matches!(e, ParseError::Forbidden);
    }

    #[test]
    fn t_no_match() {
        let e = parse_command("/unknown something").err().unwrap();
        matches!(e, ParseError::NoMatch);
    }
}