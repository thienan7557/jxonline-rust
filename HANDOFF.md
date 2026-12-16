# HANDOFF — JX Online Rewrite (macOS playable build)

Tài liệu bàn giao để nghiệm thu và phát triển sâu tiếp. Cập nhật tại lát M-playtest-recheck (trên HEAD `28b396d78`),
branch `dev`, repo riêng tư https://github.com/thienan7557/jxonline-rewrite

---

## 1. Chơi ngay trên macOS (3 cách)

### Cách 1 — App bundle có sẵn (nhanh nhất)

Sau khi build (mục 2), mở trực tiếp:

```bash
open "dist/JXOnline.app"
# hoặc chạy binary trong bundle (tự tìm data trong Contents/Resources/data):
"dist/JXOnline.app/Contents/MacOS/client" 127.0.0.1:6666
```

App cần một **gameserver** đang chạy (mục 2.2) — client một mình không vào game được.

### Cách 2 — Build bundle từ mã nguồn

```bash
cd "/Volumes/JXSERVER FULL/ALL JX/jxserver-rust"
bash packaging/macos/build_app.sh          # build release + copy full data (1.2G), ký ad-hoc
# biến thể phát triển nhanh (link data thay vì copy, binary debug):
SKIP_BUILD=1 LINK_DATA=1 bash packaging/macos/build_app.sh
```

Yêu cầu: Rust toolchain, `lua@5.4` (Homebrew, cho gameserver), macOS 11+ (ghi chú CI cảnh báo
Homebrew sẽ ngừng `lua@5.4` từ 2027-08-26 — chưa ảnh hưởng hiện tại).

### Cách 3 — Chạy dev trực tiếp (cho người phát triển)

```bash
cargo build -p client -p gameserver
./target/debug/gameserver data/server 6666 &
./target/debug/client data/client 127.0.0.1:6666
```

Đăng ký tài khoản ngay trên màn hình đăng nhập (nút chuyển Đăng nhập/Đăng ký), tạo nhân vật,
vào game. Có sẵn tài khoản test trong DB local (gitignored): `test01 / test1234`,
nhân vật `TestHero`, `KiemSi01` (trong `data/server.sqlite` — file này không nằm trong git).

## 2. Kiến trúc tổng thể

Fork độc lập của `jxonline-rust` (Rust workspace, Bevy 0.20 phía client). Giao thức client↔server
là **text-line tự thiết kế** (không tương thích ngược với client gốc) — đây là quyết định có chủ ý
từ đầu dự án vì fork phát triển độc lập.

```
bins/client        Bevy game client (toàn bộ UI/HUD/panel nằm ở đây, xem mục 3)
bins/gameserver    Server: listen.rs (protocol/command), lua_vm.rs (script NPC/quest),
                   player.rs (stat_line, equip), item.rs (catalog), store.rs (SQLite + memory)
bins/pak-unpack    Giải nén/trích file từ .pak của client gốc (NRV2B)
bins/pak-export    Export dữ liệu client
crates/jx-spr      Parser sprite SPR dùng chung
crates/jx-data     Đọc TabFile/INI/data roots dùng chung
crates/jx-pak      Định dạng/trích xuất pak dùng chung
data/client        Dữ liệu client đã trích + sprite bổ sung chọn lọc (~1.1G, toàn bộ được git theo dõi: 21.836 file)
data/server        Settings/script/map của server (1254 script Lua theo boot, gồm bản gốc + các lát port của T2-*/M-*; 53 file settings; world 61 slot listed, 57 slot có .wor / 56 map nạp được thực tế (world 100 thiếu thư mục region nên no playable spawn; world 101 Đạo Hương có region server từ T2-4a; world 44 Tống Kim từ M-songjin), gồm 1 Phượng Tường (T2-4a), 37 Biện Kinh (T2-4b), 25 Đường Môn, 11 Thành Đô, 13 Nga Mi, 49 Thiên Nhẫn, 103 Thiếu Lâm, 183 Ngũ Độc, 154 Thúy Yên, 131 Côn Lôn, 115 Cái Bang, 44 Tống Kim (M-songjin) và 4 map con trong nhà chứa trainer tầng 20: 109 Thiếu Lâm `方丈禅室`, 186 Ngũ Độc `墨蛛寨`, 16 Nga Mi `前殿`, 161 Thúy Yên `主房`, mỗi map 1 NPC trainer)
packaging/macos    build_app.sh + Info.plist + JXOnline.icns
```

Lưu trữ: SQLite qua trait `Store` (2 impl: SqliteStore + InMemoryStore cho test).
Schema hiện tại **v7** (v3 thêm cột mirror JSON typed cho skills/bag/equipped/tasks/event_items —
decode fail-closed; v4 thêm bảng `personal_notes`; v5 thêm `return_world`/`return_x`/`return_y` cho điểm quay về
town-portal; v6 thêm `lead_exp`/`lead_level`/`repute`; v7 thêm `storage` (JSON items) + `storage_cash` cho rương chứa đồ per-character).
Mọi thay đổi trạng thái nhân vật đi qua pattern clone-before → mutate → `commit_change`
(rollback khi lưu lỗi).

## 3. Client UI — các module chính (`bins/client/src/`)

| File | Vai trò |
|---|---|
| `main.rs` | App wiring, Form/AuthFlow, network thread, panel driver, shot hooks, gửi lệnh (`send_actions`, `send_charsel_actions`) |
| `ui.rs` | Loader INI login (`spawn_ui` + rebase tọa độ tương đối), `Widget` buttons cho login |
| `charsel_ui.rs` | Màn hình chọn/tạo nhân vật (carousel + preview composite từ sprite nhân vật) |
| `hud_ui.rs` | HUD trong game: thanh máu/mana/exp sprite, khung đáy, toolbar icon, minimap hook, panel Trạng thái (F3), Võ công (F5, lưới phân trang), Nhật ký nhiệm vụ (F6, 2 tab), hotkey F3–F6/F9 |
| `minimap.rs` | Minimap vuông 128px góc phải-trên + bản đồ mở rộng |
| `inv_ui.rs` | Hành trang (F4): 10 ô trang bị + 30 ô túi, tooltip thuộc tính dòng ẩn/hiện |
| `shop_ui.rs` | Cửa hàng NPC: mua từ catalog `buysell.txt`, bán đồ, hai chế độ Mua/Bán |
| `dialog_ui.rs` | Hội thoại NPC + dòng tin hệ thống (msg feed) |
| `chat_ui.rs` | Chat broadcast: list tin (wrap theo bề rộng glyph), ô nhập Enter + IME |
| `settings_ui.rs` | Cài đặt (F10): slider Nhạc/Hiệu ứng/Độ sáng (exposure EV thật), fullscreen (F11) |
| `audio.rs` | Nhạc/effect qua cpal/CoreAudio (macOS), master + sfx volume riêng |
| `world.rs`, `npcres.rs`, `pathfind.rs` | Stream map, NPC, tìm đường A* |

Quy ước chung đã established qua nhiều lát: panel nào cũng theo mẫu
spawn/sync/update tách riêng, khung sprite full-frame từ INI ctc ở đúng tọa độ,
và mọi lát đều phải có test + chụp ảnh thật + verifier khác họ model trước khi commit.

## 4. Các lát đã hoàn thành (theo thứ tự)

1. **macOS khởi động** — sửa xung đột query Bevy ở màn chọn nhân vật; Metal render.
2. **Lưu trữ v2/v3** — tài khoản (argon2), nhân vật, kỹ năng/túi/trang bị/tasks/event_items,
   giao dịch lưu nguyên tử + rollback, một tài khoản một phiên online, pending-close tự thử lại.
3. **Pak pipeline** — flag nén `0x20000000` = cùng luồng NRV2B; bỏ qua entry không hỗ trợ có báo cáo
   riêng; nhãn NPC `NormalNpc`/`SpecialNpc` chạy được ở cả export lẫn runtime.
4. **Luồng xác thực** — đăng ký/đăng nhập/danh sách/tạo (`createchar <name> [series [sex]]`,
   series 0=Kim..4=Thổ, sex 0=Nam/1=Nữ, phái chọn khi nhập môn chứ không lúc tạo) /
   chọn nhân vật / đăng xuất, kèm driver tự động cho kiểm thử (`JX_AUTOPANEL`, `JX_PANEL_ACTION`).
5. **Màn hình đăng nhập ctc** — đúng INI `uinewlogin/登陆.ini`, sprite trích vào repo, text sáng đọc được.
6. **Âm thanh macOS** — cpal/CoreAudio thật (đã nghe nhạc trong game), fallback tắt tiếng giữ nguyên.
7. **App bundle + CI** — `packaging/macos/`, `LINK_DATA` cho dev / full-copy cho phát hành,
   ký ad-hoc; CI Linux xanh; job macOS gần đây không được GitHub cấp máy chạy (không phải lỗi code).
8. **HUD đợt 1** — thanh máu sprite, minimap vuông, khung đáy toàn màn hình, toolbar icon 20px
   đúng INI `工具控制条.ini` (5 nút chức năng thật, còn lại trang trí ở thời điểm đó).
9. **Panel Võ công (F5)** — khung `技能.spr`, lưới 5×5, tab, chi tiết kỹ năng; **phân trang** khi >25 kỹ năng.
10. **Hành trang (F4)** — khung `daojumianban.spr` 214×454, túi 6×5 ô 28px, tiền, 3 nút đáy; tooltip dòng ẩn/hiện theo cơ chế kích ẩn 5 hệ.
11. **Thuộc tính (F3)** — khung theo giới tính `装备和属性-男/女.spr`, cộng điểm 4 thuộc tính, nút mở hành trang.
12. **Nhật ký nhiệm vụ (F6)** — khung `任务记事.spr`, tiến độ nhiệm vụ tân thủ đếm thật từ server
    (Task 33 + task_temps 28/29/30 qua stat_line), 2 tab khớp hình vẽ sẵn.
13. **Ghi chép cá nhân end-to-end** — bảng `personal_notes` (v4), lệnh `getnotes`/`setnotes`,
    editor đa dòng trong panel (Enter xuống dòng, Esc hủy, khóa phím đi lại khi sửa),
    hiển thị 14 dòng + cuộn chuột/phím tới mọi đoạn, editor tự theo con trỏ.
14. **Cửa hàng NPC** — `Sale(n)` trong script Lua → server gửi danh sách hàng từ `buysell.txt`,
    lệnh `buy {sale} {tpl}` / `sell {uid}` có validate shop-đang-mở + quyền sở hữu + tiền thật,
    panel đúng INI `买卖界面` (mua/bán/sửa trang trí).
15. **Xóa nhân vật** — `delchar` có validate chủ sở hữu + không online, nút Del bấm hai lần xác nhận trong 5 giây.
16. **Chat** — Enter mở ô nhập (IME tiếng Việt thật), broadcast cùng world qua `pending_events`,
    wrap theo bề rộng glyph (CJK không bị cắt), ô nhập tự cuộn theo đuôi.
17. **Cài đặt** — slider Nhạc (master) / Hiệu ứng (hệ số sfx riêng) / Độ sáng (exposure EV −2..+2,
    50 = trung lập), fullscreen borderless ↔ cửa sổ 800×600 (F11 hoặc nút trong panel), đồng bộ âm lượng thật khi vào game.
18. **Icon ứng dụng** — `JXOnline.icns` tự vẽ (nền mực đậm, hình thoi kiếm vàng, chữ JX), `CFBundleIconFile`, copy vào bundle lúc đóng gói.
19. **Vòng đối chiếu toàn màn hình** — chụp đủ 10 màn hình 800×600 đối chiếu INI gốc: vá rò rỉ lớp đăng nhập qua màn chọn nhân vật + tofu font login.
20. **Bundle release** — build full-copy từ HEAD, chạy binary trong bundle từ thư mục khác (tự tìm data qua Resources), chụp trong game thành công. Phát hiện+và sửa lỗi phân loại tham số dòng lệnh (host:port đứng một mình bị nhận nhầm thành đường dẫn data).
21. **Các hệ gameplay M0–M6** — Station/WayPoint/Wharf + `PrePay` (trừ tiền/hoàn tiền, trạm đã đi qua lưu tasks 201-203/210-217, xa phu Thành Đô port); hẹn giờ theo nhân vật (`SetTimer`/`StopTimer`/`GetRestTime`, callback `OnTimer` qua `TimerTask.txt`, lưu tasks 220/221); công thức sát thương/mana chiêu chủ động `GetSkillLevelData` tiền tính lúc boot + hiệu ứng đạn client cho 45/47; lớp phủ Việt hoá `data/vi/overlay.tsv` (901 mục) + `data/vi/string_ids.tsv` (8 id `Say` của `Station.lua`) + `data/vi/npc_names.tsv` (838 tên hiển thị NPC/quái, M-vi-npcnames) + `data/vi/obj_names.tsv` (99 tên hiển thị obj, M-vi-objnames) + `data/vi/item_names.tsv` (783 mục/827 template tên hiển thị vật phẩm, M-vi-itemnames); công cụ manifest parity `scripts/parity/scan.py` + `data/parity/*.csv`; kịch bản chơi thử tự động `scripts/playtest/` (`run.sh` một lệnh, `smoke.py` Python stdlib).
22. **Rương chứa đồ — nền server (M-chest1) + UI client Bevy (M-chest2) + vòng đời chặt hơn (M-chest3)** — `OpenBox()` Lua → `ScriptOutcome.open_box`/`Role.active_box` (bỏ stub message), dòng protocol `box <cash>`/`boxitem`/`box_end`, lệnh `boxput <uid>` / `boxget <uid>` / `boxcashput <amount>` / `boxcashget <amount>` (kiểm `no_box`, `no_item`, `box_full` 60, `bag_full` 30, `bad_amount`, `not_enough_cash`, rollback `save_failed`), lưu bền SQLite schema v7 (`storage` + `storage_cash`) có test migration v6→v7, relog file DB thật và rollback. Ở M-chest1 client Bevy chưa có UI rương (khi đó bỏ qua line mới an toàn); **M-chest2 đã thêm panel “Rương đồ” 6×10 cạnh hành trang, parse `box`/`boxitem`/`box_end`, click túi→`boxput`/click rương→`boxget`, nút “Cất hết tiền”/“Lấy hết tiền”, đóng khi dialog/warp/mất kết nối/relog**, test client 100 passed; **M-chest3 đã đóng `active_box` ngay khi chết/hồi sinh, khi mở `Sale`/`openshop` hoặc talk/choose/obj không còn mở rương, và khi `move`/`jump` xa quá `EXEC_DISTANCE = 200` so với vị trí mở rương (`Role.box_pos` runtime, không persist), đồng thời xử lý `outcome.open_box` ở role timer/mission timer/trap/NPC OnDeath (death settle cố ý không mở rương khi đang chết)**, test gameserver 305 + client 100 passed; backlog còn lại grid footprint/kéo thả/đồng bộ từng item/ô nhập số tiền/client tự đóng panel khi server `fail no_box` (`BAO_CAO.md` mục M-chest2, M-chest3).

## 5. Kiểm chứng hiện tại (tại HEAD)

- `cargo test -p client`: **103 passed** (97 cũ + 3 test rương M-chest2 + 1 test parse dòng `npc` tên tiếng Việt M-vi-npcnames + 2 test parse tên vật phẩm tiếng Việt có dấu M-vi-itemnames)
- `cargo test -p gameserver`: **320 passed** + 17 integration (gồm store, protocol persistence, shop, chat, delchar, notes, leveling, travel, timer, overlay M-vi-cities/M-vi-rest, tên hiển thị NPC/quái M-vi-npcnames, tên obj tương tác M-vi-objnames, tên hiển thị vật phẩm M-vi-itemnames, rương chứa đồ M-chest1/M-chest3)
- Gate bắt buộc trước khi tuyên bố xong bất kỳ lát nào: `~/harness/gates/verify.sh .` → `PASS`
  (harness cá nhân nằm ngoài repo tại `~/harness/`; CI GitHub cũng chạy cùng bộ test)
- Playtest tier 1 một lệnh: `bash scripts/playtest/run.sh` (build gameserver, DB tạm `mktemp -d`, `JX_DEV=1` chỉ cho server cổng 0, chạy `smoke.py` qua TCP thật; đã PASS hai lần liên tiếp với DB tạm mới; chạy lại PASS toàn bộ a–i tại HEAD `28b396d78` sau các lát T2-*/M-*, xem `BAO_CAO.md` mục M-playtest-recheck)
- Mỗi lát UI đều có ảnh chụp thật 800×600 bằng client chạy thật (binary trực tiếp; script chụp
  nằm ngoài repo ở thư mục tạm của máy phát triển — xem mục 7 để tái tạo)
- Mỗi lát đều qua verifier độc lập khác họ model với bên viết; các verdict FAIL điển hình đã vá:
  click xuyên UI làm nhân vật đi bộ, mua đồ ngoài danh sách shop, gõ chat điều khiển nhân vật,
  reply thiếu terminator gây deadlock luồng mạng, vùng giới tính che nút tạo nhân vật

## 5.1 Tình trạng tier 1 (1–20)

- Đã chạy trọn tuyến chính qua giao thức thật (`scripts/playtest/smoke.py`): tạo nhân vật hệ Mộc ở Ba Lăng (world 53) → giết hươu thật lên cấp 2 (EXP tăng từng kill) → `addexp` dev lên cấp 10 → talk đệ tử Đường Môn nhập phái (nhận 43,44,45,46; chưa có 47,48) → quit/relogin giữ world 25 + phái + kỹ năng → move qua trap `唐门to成都.lua` (ô trap suy từ `Region_S.dat` nhị phân) → Thành Đô (world 11) → xa phu Thành Đô chọn Giang Tân trừ đúng 100 lượng → thuyền phu Giang Tân về Ba Lăng trừ đúng 400 lượng → giết hươu quanh Ba Lăng EXP tăng.
- Combat thật kiểm được: quái `梅花鹿`/`白猪`/`金猫` tầm cấp 1–5 quanh Ba Lăng, rơi tiền/trang bị, nhặt, mặc trang bị, công thức chỉ số và `stat_line` (test `leveling_loop_kill_loot_equip_stats_and_relog`); hồi sinh theo `RevivePos.ini`; chiêu 45/47 dùng công thức thật cấp 1..20 (47/48 học ở lv20 bằng test giao thức, chưa nằm trong playtest một lệnh).
- Việt hoá đã phủ tuyến tân thủ Ba Lăng + thuyền phu Giang Tân + xa phu Thành Đô, **toàn bộ 25 world CITIES** (`BAO_CAO.md` mục M-vi-cities: 463 talker script + 31 helper Include) và **toàn bộ 39 world nạp được có talker + helper Include** (`overlay.tsv` **901 mục**, `string_ids.tsv` 8 mục, `npc_names.tsv` **838** tên hiển thị NPC/quái đã phủ `npcs`/nameplate + `msg` combat, nội bộ `npc.name` vẫn giữ Hán; `item_names.tsv` **783 mục/827 template** đã phủ tên hiển thị vật phẩm ở túi/trang bị/rương/shop/ground + msg server dựng, 0 Hán, nội bộ `ItemTemplate.name`/`ItemInstance.name`/`HaveItem` vẫn giữ Hán có chủ ý, xem mục M-vi-itemnames; 510/517 talker script hiện có + 22 helper Include = 0 chuỗi Hán hiển thị còn sót, 7 script `NOT_YET_PORTED`, xem mục M-vi-rest/M-vi-npcnames); tên bản đồ tier 1 trên minimap/title đã tiếng Việt (thêm Nga Mi world 13 và Thiên Nhẫn world 49 ở T2-2b, Thiếu Lâm world 103 ở T2-2d, Ngũ Độc world 183 ở T2-2e, Thúy Yên world 154 ở T2-2f, Côn Lôn world 131 ở T2-2g, Cái Bang world 115 ở T2-2h, Phượng Tường world 1 ở T2-4a, Biện Kinh world 37 ở T2-4b (Đạo Hương Thôn world 101 đã có từ trước); map con T2-3b: world 109 `Thiền Phòng`, 186 `Mặc Chu Trại`, 16 `Nga Mi Điện`, 161 `Thúy Yên Phòng`; world 60 `前殿` của Thiên Vương là `Thiên Vương Điện`, phân biệt với world 16 `前殿` theo thư mục cha, T2-3c).
- Nhập môn ở Ba Lăng đã kiểm chứng bằng test ma trận (T2-1) cho 4 phái ngoài Đường Môn: Nga Mi (nữ, Thủy), Võ Đang (Thổ), Thiên Nhẫn (Hỏa), Thiên Vương (nam, Kim); cấp 10, hệ/giới tính đúng, vào phái và học chiêu theo `go()` của script (Nga Mi 80, Võ Đang 153, Thiên Nhẫn 135, Thiên Vương 29/30/31); chiêu Req≤20 còn lại của Thiên Vương/Võ Đang/Thiên Nhẫn/Côn Lôn/Cái Bang học ở NPC trainer map nhà theo cấp (T2-3a: world 60/84/49/131/115) và Nga Mi 82 ở NPC `emnpc09` (world 13); chiêu Req≤20 còn lại của Nga Mi, Thiếu Lâm, Ngũ Độc, Thúy Yên: học ở trainer tầng 20 trong 4 map con đã nạp ở T2-3b, script viết ở T2-3c (world 109 `方丈玄因` dạy Thiếu Lâm 3–9, 11–13; world 186 `桑珠` dạy Ngũ Độc 60–62, 64, 66, 67; world 16 `妙隐` dạy Nga Mi 77, 79, 81, 83, 84; world 161 `尹含烟` dạy Thúy Yên 95–97, 100, 101, 103, 104; xem `BAO_CAO.md` mục T2-3a, T2-3b, T2-3c). Map môn phái: world 59 (Thiên Vương) và 81 (Võ Đang) đã nạp nên warp thật; world 13 (Nga Mi) đã nạp ở T2-2a và world 49 (Thiên Nhẫn, `中原北区\天忍教\天忍教室内3`, tầng 3 trong nhà) đã nạp ở T2-2b và world 103 (Thiếu Lâm, `中原北区\少林派\少林派`) đã nạp ở T2-2d và world 183 (Ngũ Độc, `江南区\五毒教\五毒`) đã nạp ở T2-2e và world 154 (Thúy Yên, `西南南区\翠烟门\翠烟`) đã nạp ở T2-2f và world 131 (Côn Lôn, `西北北区\昆仑派\昆仑派`) đã nạp ở T2-2g và world 115 (Cái Bang, `中原南区\丐帮\丐帮`) đã nạp ở T2-2h nên cũng warp thật; toàn bộ 9 phái tuyển ở Ba Lăng (trừ Đường Môn có từ trước) đều warp thật. Mười NPC tuyển đệ tử ở Ba Lăng (như server1) đều đã có script trong `data/server/script/两湖区/巴陵县/npc`: 5 NPC `巴陵县_*` ở trên và 5 NPC `巴陵_职能_*` (Thiếu Lâm/Ngũ Độc/Thúy Yên/Côn Lôn/Cái Bang, T2-1fix, viết lại theo mẫu repo, đã kiểm bằng test ma trận). Mọi map đích của các phái tuyển ở Ba Lăng đã nạp (13, 49, 59, 81, 103, 115, 131, 154 và 183 đều trong `WorldSet.ini`); **5 NPC `巴陵_职能_*` đã có instance trong map Ba Lăng từ T2-2c** (chèn 5 mục vào 5 file `Region_S.dat` của world 53 theo đúng mô hình dữ liệu gốc; world 53 có 1169 NPC, trước đó 1164; người chơi gặp, nói chuyện và nhập phái được qua giao thức thật, Thiếu Lâm warp thật tới world 103 từ T2-2d và Ngũ Độc warp thật tới world 183 từ T2-2e và Thúy Yên warp thật tới world 154 từ T2-2f và Côn Lôn warp thật tới world 131 từ T2-2g và Cái Bang warp thật tới world 115 từ T2-2h). Chi tiết trong `BAO_CAO.md` mục T2-1, T2-1fix, T2-2c, T2-2d, T2-2e, T2-2f, T2-2g, T2-2h, T2-3a, T2-3b và T2-3c.
- Điểm đến xa phu/bến: menu của các trạm đã nạp (Ba Lăng, Nam Nhạc, Giang Tân, Thành Đô, Tương Dương, Dương Châu) tới được thật Phượng Tường (world 1) và Đạo Hương (world 101) từ T2-4a và Biện Kinh (world 37) từ T2-4b (điểm đáp `Station.txt` id 4 `1598,3000`; giá Tương Dương 200, Thành Đô/Dương Châu 300, Giang Tân 400); Long Tuyền là lỗi dữ liệu gốc (`Station.txt` id 12 `COUNT=0`, không có điểm đến) nên luôn hoàn tiền; Chu Tiên (100) và Vĩnh Lạc (99) không hiện trên menu nào của trạm đã nạp (`StationFun` cắt 6 mục đầu).
- Giới hạn còn lại chính: portal obj của Đường Môn (`传送门1/2`) đã kích hoạt được qua lệnh `obj <id>` (M-obj-portal: 2 instance template 39 chèn vào `Region_S` 248/v_163 và 219/v_179, `ReturnFromPortal()` đưa về điểm đã ghi một lần; nhãn tên obj đã tiếng Việt ở M-vi-objnames — `obj_names.tsv` 99 mục, phủ toàn bộ 26/26 tên obj interactive/285 instance trên 57 world đã nạp, 0 Hán; lịch sử trước đó nhãn `传送点` còn chữ Hán); **mission API** đã có MissionV/timer (M5.2) và quản lý player `AddMSPlayer`/`DelMSPlayer`/`PlayerIndex` (M-mgr); mới `GetName`/`SetLogoutRV` tra role theo `PlayerIndex`; world 44 Tống Kim đã nạp thật và nối signup qua 2 NPC 主管 + đóng mission `CloseMission`/`GameOver` về đúng điểm trại/revive phe (M-songjin), giết lính/đại tướng chết đã đếm và trao thưởng `WinBonus`/`Msg2MSGroup`/`AddGlobalCountNews` + hồi sinh/土地符 đúng điểm `[44]` (M-songjin2; M-songjin2-fix vá guard `AddLeadExp` khi nhân vật đang chết `life<=0`, xác nhận `GetNextPlayer`/tie top killer theo đúng thứ tự newest-first của C++ `KLinkArray::Insert`, bổ sung test migrate v5→v6 + `SqliteStore` file tạm/relog thật và phủ hồi sinh 2×2; limitation còn lại: `sj_aryItems` genre 6 chỉ gửi message không gọi `AddItem` (M-additem-args đã đóng limitation `AddItem` áo `WinBonus` bỏ luck `p4`/itemLevel `6,6`: đã đọc đủ 12 arg + sinh magic theo `magicattrib.txt`, `GetLucky` đăng ký trả 0, xem `BAO_CAO.md` mục M-additem-args), `AddGlobalCountNews` bỏ `nTime`/không có kênh `UI_NEWSINFO` mà phát `msg` thường, `repute` lưu cột riêng thay task value 100; `GetRepute` đã đăng ký ở T2-sects đọc cột `repute`, `GetLeadLevel` còn backlog), lịch tự mở/đóng trận Tống Kim đã chạy theo `settings/systemtimetask.txt` (mở 20:00 hằng ngày qua `定时任务触发.lua`, đóng qua timer 4/5 → `CloseMission`/`GameOver`; scheduler + `SubWorldID2Idx`/`GetGlbValue`/`SetGlbValue`/`RunMission`/`GetPMParam`/`SetPMParam` đã cài ở M-songjin3), script `主角死亡*.lua` + `SetDeathScript`/`NpcIdx2PIdx`/hook chết theo `PlayerIndex` đã được port/cài ở M-songjin4 (header khôi phục 4 dòng `SetDeathScript`, xem `BAO_CAO.md` mục M-songjin4), chỉ còn backlog phần `ShowTheKing`/`GiveBackBonus`/`WriteLog` chưa có trong header/engine (xem `BAO_CAO.md` mục M-songjin/M-songjin2/M-songjin2-fix/M-songjin3/M-songjin4); **EqtLimit** (yêu cầu vũ khí phi tiêu của 47), **DoT/buff** (`poisondamage_v`, `add*damage_v`), **kháng hệ** của quái chưa có; đường dùng 土地符 (lệnh `use <uid>`, M2.6d) đã ghi `return_pos` và menu “Nơi trở về” của xa phu đã đưa về đúng điểm đó một lần, nhưng chưa có đường nhận vật phẩm 土地符 trong game (shop/rơi) nên chỉ đặt qua test; danh sách trạm bị cắt 6 mục theo `Station.lua`; quét Việt hoá hội thoại toàn bộ 39 world nạp được có talker + helper Include đã 0 chuỗi Hán hiển thị (M-vi-cities + M-vi-rest, overlay 901 mục); tên hiển thị NPC/quái đã phủ 838/838 tên ở `npcs` reply/nameplate và `msg` combat (M-vi-npcnames, `npc_names.tsv`), nội bộ `npc.name` giữ Hán cho script/logic; tên hiển thị vật phẩm đã phủ 827/827 template ở `bag`/`eq`/`boxitem`/`goods`/`drop` + msg server dựng (M-vi-itemnames, `item_names.tsv` 783 mục, 0 Hán), nội bộ `ItemTemplate.name`/`ItemInstance.name`/`HaveItem` giữ Hán có chủ ý; còn 7 script chưa port.

## 6. Việc còn vướng (đã biết, có chủ ý để lại)

1. **Tóc mặc định nhân vật nữ** — sprite `FM_HR_019_*` không tồn tại trong repo, trong cây loose của
   Client_VLTK, hay trong cả 31 pak của nó (đã kiểm tra bằng tên file lẫn pak ID). Nhân vật nữ vẫn
   xem trước/thân hình đầy đủ, chỉ thiếu tóc mặc định. Cần nguồn dữ liệu khác hoặc tự vẽ sprite mới.
2. **Notarization** — app mới ký ad-hoc. Qua Apple notarization cần tài khoản Apple Developer
   Developer ID trả phí; chưa có nên chưa làm. Máy khác có thể bị Gatekeeper chặn.
3. **Giới hạn hiển thị editor** — bản nháp dài quá ~13 dòng trong editor chỉ thấy đoạn cuối
   (con trỏ luôn ở cuối nên không mất vị trí gõ; dữ liệu lưu luôn đủ). Muốn xem đoạn đầu khi sửa
   cần cơ chế cuộn trong editor (hiện cuộn chỉ có ở chế độ xem).
4. **Nút Xóa Nhân Vật / tab Cá nhân** — đã hoạt động thật (xóa) / hiển thị+ghi được (notes);
   riêng nút Xóa trong màn chọn nhân vật là bản thân của protocol `delchar`, còn nút "Xóa" vẽ sẵn
   trong khung Nhật ký (trang Hệ thống) là trang trí theo khung gốc, không có chức năng xóa dòng nhật ký.
5. **Tier 1 còn thiếu** — phần còn lại của mission API (giới hạn ở `BAO_CAO.md` mục M-mgr; portal Đường Môn đã kích hoạt ở M-obj-portal), `EqtLimit`/DoT/kháng hệ,
   nguồn nhận 土地符 trong game (đường dùng `use <uid>` đã có từ M2.6d, chưa có shop/rơi), quét Việt hoá hội thoại toàn bộ 39 world nạp được có talker + helper Include đã phủ 0 chuỗi Hán hiển thị (M-vi-cities + M-vi-rest, overlay 901 mục); tên hiển thị NPC/quái đã phủ 838/838 tên (M-vi-npcnames, `npc_names.tsv`) ở `npcs` reply/nameplate và `msg` combat, nội bộ `npc.name` giữ Hán; tên hiển thị vật phẩm đã phủ 827/827 template (M-vi-itemnames, `item_names.tsv` 783 mục, 0 Hán) ở `bag`/`eq`/`boxitem`/`goods`/`drop` + msg server dựng, nội bộ/tên script `HaveItem` giữ Hán có chủ ý; còn 7 script chưa port; xem mục 5.1.
6. **UI rương chứa đồ client Bevy (M-chest2) + vòng đời server (M-chest3)** — server + protocol đã sẵn (M-chest1); client đã có panel rương 6×10, parse `box`/`boxitem`/`box_end`, click túi→`boxput`/click rương→`boxget`, nút “Cất hết tiền”/“Lấy hết tiền”, đóng khi dialog/warp/mất kết nối/relog (xem `BAO_CAO.md` mục M-chest2). M-chest3 đã đóng rương phía server khi chết/hồi sinh, mở `Sale`/`openshop`, talk/choose/obj không dialog, và `move`/`jump` xa quá `EXEC_DISTANCE = 200` (hoặc đổi world), đồng thời áp `open_box` ở timer/mission timer/trap/NPC OnDeath (xem mục M-chest3). Backlog còn lại: grid footprint 6×10 trực quan theo width×height, kéo thả item, đồng bộ từng item kiểu C++ (`s2c_syncitem`/`s2c_removeitem`), client tự đóng panel khi server trả `fail no_box` do đi xa, ô nhập số tiền tùy ý, tooltip full thuộc tính trong rương.
7. **Việt hoá còn lại ngoài tên vật phẩm** — tên NPC/quái (`npc_names.tsv` 838) và tên obj (`obj_names.tsv` 99) và tên vật phẩm hiển thị (`item_names.tsv` 783) đã phủ; còn tên kỹ năng/chiêu thức (client `hud_ui.rs` đọc `SkillName` từ `data/client/settings/Skills.txt`), tên phái/hiệp khách nếu hiển thị. Sau M-vi-itemnames-fix, msg script `AddItem` đã ưu tiên `item_names.tsv` trước nên 11 khóa lệch với `overlay.tsv` dùng đúng tên bảng và khớp `bag`; overlay chỉ còn fallback cho tên ngoài `item_names`, còn 22 khóa tên item cũ trong `overlay.tsv` được giữ cho test M-vi-cities xanh; định danh item/script (`HaveItem`…) và `npc.name` cố ý giữ Hán.

## 7. Cách phát triển sâu tiếp (gợi ý theo thứ tự giá trị)

1. **Chiều sâu gameplay từ dữ liệu gốc**: repo chứa 1254 script Lua (boot đếm; bản gốc + các lát port T2-*/M-* theo `BAO_CAO.md`, gồm 14 script Tống Kim của M-songjin) và 53 file settings (đếm qua `git ls-files`) trong
   `data/server`; boot chỉ đếm/lập chỉ mục file, script được đọc và chạy khi dùng (tham chiếu `server clone/server1`). Phần lớn quest/NPC hội thoại đã chạy qua
   lua_vm (Talk/Say/GetTask/SetTask/HaveItem/DelItem/Sale...). Việc lớn tiếp theo là rà soát các
   hàm Lua còn là stub/no-op trong `lua_vm.rs` (tìm `cb_noop`/stub còn lại; riêng `OpenBox` đã nối rương
   chứa đồ thật ở M-chest1 — server-side xong, UI client Bevy đã bổ sung ở M-chest2, còn backlog grid footprint/kéo thả/đồng bộ từng item).
2. **Độ trung thực của catalog cửa hàng**: mã trong `buysell.txt` hiện được hiểu là chỉ số-1 vào
   danh sách template theo thứ tự load của server này — hàng bán là thật và giá thật, nhưng chưa
   khớp 1-1 với engine gốc. Muốn chuẩn từng món cần đối chiếu bảng mã gốc với file item gốc.
3. **Cá nhân hóa/Ghi chép nâng cao**: editor đa dòng hiện con trỏ luôn ở cuối (không di chuyển
   giữa văn bản, không cuộn xem đoạn đầu khi sửa); muốn đúng chất editor cần hàng đợi con trỏ + cửa sổ cuộn trong editor.
4. **Độ sáng**: đã có exposure EV thật; nếu muốn nâng cấp tiếp theo hướng color grading
   (nhiệt độ màu, bão hòa) thì component `ColorGrading` đã sẵn ở camera.
5. **Hiệu năng/ký số phát hành**: build release hiện ~84MB binary + 1.1G data; muốn phát hành
   thật cần Developer ID + notarization + cân nhắc đóng gói data dạng pak thay vì thư mục rời.
6. **Kiểm thử tự động tái lập**: các script chụp/kiểm thử nằm ở thư mục tạm ngoài repo
   (`run_test.py`, `run_panel_test.py`, `run_preview_test.py`, `run_release_app_test.py`,
   `run_notes_shot.py`...). Muốn CI chụp ảnh thì cần đóng gói lại các script này vào repo kèm
   gameserver chạy nền — hiện CI chỉ chạy unit test.

## 8. Lệnh/env hữu ích khi kiểm thử bằng tay

```bash
cargo test -p client -p gameserver        # toàn bộ unit/integration test
~/harness/gates/verify.sh .               # gate bắt buộc (nếu có harness cá nhân)
JX_WINDOW=800x600 JX_OPEN_PANELS=1 ...    # mở sẵn panel thuộc tính + võ công khi vào game
JX_OPEN_INV=1 / JX_OPEN_QUEST=1           # mở sẵn hành trang / nhật ký (thêm JX_OPEN_QUEST_TAB1=1 để vào thẳng tab Cá nhân, JX_OPEN_QUEST_EDIT=1 mở editor, JX_OPEN_QUEST_SCROLL=1 cuộn lên đầu ghi chép)
JX_OPEN_SHOP=10                           # mở thử cửa hàng qua lệnh openshop (dev)
JX_OPEN_CHAT='tin nhắn'                   # mở ô chat với sẵn nội dung (để chụp ảnh)
JX_OPEN_SETTINGS=1 JX_BRIGHTNESS=90       # mở cài đặt với độ sáng đặt trước
JX_ARM_DELETE=1                           # nút Xóa Nhân Vật ở trạng thái chờ xác nhận (chụp ảnh)
JX_SHOT=/path/shot.png                    # client tự chụp rồi thoát khi vào game xong
JX_AUTOLOGIN=user:pass                    # tự đăng nhập + chọn nhân vật đầu tiên
bash scripts/playtest/run.sh              # playtest tự động tier 1 một lệnh (DB tạm, server cổng 0, JX_DEV=1 cho server)
JX_DEV=1                                  # bật lệnh dev addexp/openshop (server + client F9; mặc định tắt)
JX_DB_PATH=/path/file.sqlite              # đổi file SQLite (mặc định data/server.sqlite; playtest dùng DB tạm)
JX_VI_OVERLAY=/path/overlay.tsv           # đổi file lớp phủ Việt hoá (mặc định <data_root>/../vi/overlay.tsv)
JX_VI_STRING_IDS=/path/string_ids.tsv     # đổi bảng id→chữ của Say(<số>) (mặc định <data_root>/../vi/string_ids.tsv)
```

Phím tắt trong game: F3 thuộc tính · F4 hành trang · F5 võ công · F6 nhật ký · F10 cài đặt ·
F11 toàn màn hình · Enter mở chat · Space/chuột phải Khinh Công (sau khi học) · M tắt tiếng ·
`-`/`=` chỉnh âm lượng tổng · phím 1/2 đổi chiêu · 3 nhảy (khi đã học Khinh Công).

## 9. Đầu mối quan trọng cho người nghiệm thu

- **Quy trình:** mọi lát đều qua: spec + acceptance criteria đo được → cài đặt →
  `cargo test` + gate + ảnh thật → verifier độc lập khác họ model → sửa finding → commit/push theo lát.
  Lịch sử này nằm trong từng commit message (văn phong "feat(client): ..." / "fix(client): ...").
- **Dữ liệu ngoài repo**: `Client_VLTK` (client Windows mẫu, ~15G, 31 pak) và bản máy chủ tham chiếu
  nằm ngoài repo trên máy phát triển — repo chỉ chứa sprite đã trích chọn lọc.
  Tuyệt đối không thay toàn bộ `data/client` bằng export hàng loạt; chỉ merge chọn lọc file thiếu.
- **DB local** `data/server.sqlite` chứa tài khoản test, đã được gitignore; xóa file này là
  quay về trạng thái sạch (server tự tạo lại từ schema mới nhất khi mở).
- **Không có code comment thừa** theo quy ước dự án (chỉ thêm comment khi không có sẽ gây hiểu lầm
  về invariant/đánh đổi — xem các comment trong `listen.rs`/`store.rs`).
