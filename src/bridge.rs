use std::sync::Mutex;

#[derive(Clone, Copy, Debug)]
pub enum UiCommand {
    SelectSpell { spell_id: u32, difficulty: u32 },
    Restart,
    SetAutoFire(bool),
    TogglePause,
    TriggerBomb,
    SetPointer { active: bool, x: f32, y: f32 },
}

static CMD_QUEUE: Mutex<Vec<UiCommand>> = Mutex::new(Vec::new());

pub fn push_cmd(cmd: UiCommand) {
    if let Ok(mut q) = CMD_QUEUE.lock() {
        q.push(cmd);
    }
}

pub fn drain_cmds() -> Vec<UiCommand> {
    if let Ok(mut q) = CMD_QUEUE.lock() {
        std::mem::take(&mut *q)
    } else {
        Vec::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HudSnapshot {
    pub spell_id: u32,
    pub difficulty: u32,
    pub hp_ratio: f32,
    pub timer: f32,
    pub max_time: f32,
    pub graze: u32,
    pub score: u64,
    pub bonus: u64,
    pub bonus_failed: bool,
    pub lives: i32,
    pub bombs: i32,
    pub paused: bool,
    pub status: u32, // 0 = playing, 1 = captured, 2 = failed (miss/timeout)
    pub autofire: bool,
    pub time_frozen: bool,
    pub rewind_active: bool,
    pub bullet_count: u32,
    pub sfx_mask: u32,
}

// SFX bitmask flags consumed by Web Audio synth in web/index.html
pub const SFX_SHOT: u32 = 1 << 0;
pub const SFX_HIT: u32 = 1 << 1;
pub const SFX_GRAZE: u32 = 1 << 2;
pub const SFX_TIME_STOP: u32 = 1 << 3;
pub const SFX_TIME_RESUME: u32 = 1 << 4;
pub const SFX_REWIND: u32 = 1 << 5;
pub const SFX_BOMB: u32 = 1 << 6;
pub const SFX_MISS: u32 = 1 << 7;
pub const SFX_CAPTURE: u32 = 1 << 8;
pub const SFX_SPELL_START: u32 = 1 << 9;

#[cfg(target_arch = "wasm32")]
pub fn emit_hud_snapshot(s: &HudSnapshot) {
    use wasm_bindgen::JsValue;
    let Some(win) = web_sys::window() else { return };
    let Ok(func_val) = js_sys::Reflect::get(&win, &JsValue::from_str("__grimoireSync")) else {
        return;
    };
    if !func_val.is_function() {
        return;
    }
    let func = js_sys::Function::from(func_val);
    let json = format!(
        "{{\"spellId\":{},\"difficulty\":{},\"hpRatio\":{:.4},\"timer\":{:.2},\"maxTime\":{:.1},\"graze\":{},\"score\":{},\"bonus\":{},\"bonusFailed\":{},\"lives\":{},\"bombs\":{},\"paused\":{},\"status\":{},\"autofire\":{},\"timeFrozen\":{},\"rewindActive\":{},\"bullets\":{},\"sfx\":{}}}",
        s.spell_id,
        s.difficulty,
        s.hp_ratio.clamp(0.0, 1.0),
        s.timer.max(0.0),
        s.max_time,
        s.graze,
        s.score,
        s.bonus,
        s.bonus_failed,
        s.lives,
        s.bombs,
        s.paused,
        s.status,
        s.autofire,
        s.time_frozen,
        s.rewind_active,
        s.bullet_count,
        s.sfx_mask,
    );
    let _ = func.call1(&JsValue::NULL, &JsValue::from_str(&json));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn emit_hud_snapshot(_s: &HudSnapshot) {}

#[cfg(target_arch = "wasm32")]
mod wasm_exports {
    use super::*;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn grimoire_select_spell(spell_id: u32, difficulty: u32) {
        push_cmd(UiCommand::SelectSpell {
            spell_id,
            difficulty,
        });
    }

    #[wasm_bindgen]
    pub fn grimoire_restart() {
        push_cmd(UiCommand::Restart);
    }

    #[wasm_bindgen]
    pub fn grimoire_set_autofire(on: bool) {
        push_cmd(UiCommand::SetAutoFire(on));
    }

    #[wasm_bindgen]
    pub fn grimoire_toggle_pause() {
        push_cmd(UiCommand::TogglePause);
    }

    #[wasm_bindgen]
    pub fn grimoire_trigger_bomb() {
        push_cmd(UiCommand::TriggerBomb);
    }

    #[wasm_bindgen]
    pub fn grimoire_set_pointer(active: bool, x: f32, y: f32) {
        push_cmd(UiCommand::SetPointer { active, x, y });
    }
}
