# Grimoire — 符卡魔导书

> Single Spell Card Practice Archive built with **Bevy 0.20 (Rust → WASM)** and deployed automatically to **GitHub Pages**.

Play online: **https://lunaluteus.github.io/grimoire/**

## Design Principles

- **Single Spell Card Practice Only**: Focused, clean, zero-latency retry (`R`), per-difficulty capture tracking, and deterministic 60Hz ECS simulation with WebGL2 HDR Bloom.
- **LuaSTG Weekly Style Remixes**: Each entry adapts a specific named original Touhou Spell Card across **红-星 + 绀 + 鬼 + 虹** (EoSD / PCB / IN / PoFV / MoF / SA / UFO / LoLK / WBaWC / UM), verifying real sequential in-game screenshots and exact mechanics before designing its creative twist.
- **Chronological Archive**: Entries are ordered by release date (newest first).

## Spell Card Index

| # | Release Date | Remix Title | Original Reference |
|---|--------------|-------------|--------------------|
| `#20` | `2026-12-20` | 梦想「八方鬼缚 · 梦想封印 · 梦想天生 ~ Shrine Mandala · Fantasy Seal · Fantasy Nature」 | 《东方永夜抄》Stage 4A & Last Word · 博丽灵梦 · 神技「八方鬼縛陣」 / 霊符「夢想封印　散」 / 「夢想天生」 |
| `#19` | `2026-12-20` | 七曜「静谧月神 · 皇家圣焰 · 贤者之石 ~ Seven Luminaries: Selene · Royal Flare · Philosopher's Stone」 | 《东方红魔乡》Extra 道中 · 帕秋莉 · 月符「サイレントセレナ」 / 日符「ロイヤルフレア」 / 火水木金土符「賢者の石」 |
| `#18` | `2026-12-20` | 咒诅「魔彩光的上海人偶 · 蓬莱丝偶戏 ~ Artful Shanghai · Hourai Marionette」 | 《东方妖妖梦》Stage 3 终符 · 爱丽丝 · 咒詛「魔彩光の上海人形」 / 咒詛「首吊り蓬莱人形」 |
| `#17` | `2026-12-18` | 神宝「蓬莱玉枝 · 梦色七彩乡 ~ Jeweled Branch · Seven-Colored Paradise」 | 《东方永夜抄》Stage 6B 终符 · 蓬莱山辉夜 · 神宝「蓬莱の玉の枝 -夢色の郷-」 |
| `#16` | `2026-12-18` | 「红色幻想乡 · 绯红夜想 ~ Scarlet Gensokyo · Crimson Nocturne」 | 《东方红魔乡》Stage 6 终符 · 蕾米莉亚 · 「紅色の幻想郷」 |
| `#15` | `2026-12-18` | 紫奥义「弹幕结界 · 境界万华镜 ~ Danmaku Barrier · Boundary Kaleidoscope」 | 《东方妖妖梦》Phantasm 终时符 · 八云紫 · 紫奥義「弾幕結界」 |
| `#14` | `2026-12-17` | 「三位一体狂想曲 · 三界交响 ~ Trinitarian Rhapsody · Tri-World Symphony」 | 《东方绀珠传》Stage Extra 终符 · 赫卡提亚 · 「トリニタリアンラプソディ」 |
| `#13` | `2026-12-17` | 「平安京的恶梦 · 碁盘幻境 ~ Nightmare of Heiankyou · Grid Phantasm」 | 《东方星莲船》Stage Extra 终时符 · 封兽鵺 · 「平安京の悪夢」 |
| `#12` | `2026-12-17` | 祟符「御社宫司大人 · 蛇神双螺旋 ~ Mishaguji-sama · Serpent Helix」 | 《东方风神录》Stage Extra 终符 · 洩矢诹访子 · 祟符「ミシャグジさま」 |
| `#11` | `2026-12-17` | 不死「火之鸟 -凤翼天翔·涅槃双翼- ~ Fire Bird · Phoenix Ascendant」 | 《东方永夜抄》Stage Extra · 藤原妹红 · 不死「火の鳥　-鳳翼天翔-」 |
| `#10` | `2026-12-17` | 「地底蔷薇 · 无意识绽放 ~ Subterranean Rose · Unconscious Bloom」 | 《东方地灵殿》Stage Extra 终符 · 古明地恋 · 「サブタレイニアンローズ」 |
| `#09` | `2026-12-17` | 禁弹「碎裂星虹 ~ Starbow Break · Prism Rupture」 | 《东方红魔乡》Stage Extra · 芙兰朵露 · 禁弾「スターボウブレイク」 |
| `#08` | `2026-12-17` | 纯符「纯粹弹幕地狱·棱镜 ~ Purely Bullet Hell · Prism」 | 《东方绀珠传》Stage 6 终符 · 纯狐 · 純符「ピュアリーバレットヘル」 |
| `#07` | `2026-12-17` | 大魔法「魔神复诵·圣堂回响 ~ Cathedral Recitation」 | 《东方星莲船》Stage 6 · 圣白莲 · 大魔法「魔神復誦」 |
| `#06` | `2026-12-17` | 核热「地底潮汐太阳 ~ Tidal Subterranean Sun」 | 《东方地灵殿》Stage 6 终符 · 灵乌路空 · 「サブタレイニアンサン」 |
| `#05` | `2026-12-17` | 散符「月蚀双瞳 ~ Eclipse of the Invisible Moon」 | 《东方永夜抄》Stage 5 · 铃仙 · 散符「真実の月(インビジブルフルムーン)」 |
| `#04` | `2026-12-17` | 秘术「一子相传之星仪 ~ Pentagram Transit」 | 《东方风神录》Stage 5 · 东风谷早苗 · 秘術「一子相伝の弾幕」 |
| `#03` | `2026-12-17` | 幽蝶「反魂蝶 -双华轮回- ~ Reflowering Cycle」 | 《东方妖妖梦》Stage 6 终符 · 西行寺幽幽子 · 「反魂蝶 -八分咲-」 |
| `#02` | `2026-12-17` | 奇术「无尽温顺的时钟眼 ~ Eternal Meek · Eye of the Storm」 | 《东方红魔乡》Stage 6 道中 · 十六夜咲夜 · 奇术「エターナルミーク」 |
| `#01` | `2026-12-17` | 时镜「双刻之界 ~ The Dual World」 | 《东方红魔乡》Stage 5 · 十六夜咲夜 · 幻世「ザ・ワールド」 |

## Controls

- `↑↓←→` / `WASD` (or pointer/touch drag): Move
- `Shift`: Focus (slow movement, hitbox & concentrated needles)
- `Z` / `J` / `Space` (`C` toggles Auto-Fire): Shoot
- `X` / `K`: Spell Bomb (`0.22s` / 13-frame deathbomb grace window)
- `R`: Instant Retry
- `P` / `Esc`: Pause
- `M`: Toggle SFX
- `B`: Toggle original Web Audio BGM (*刻桜の魔導書 ~ Grimoire of the Clockwork Cherry*)
