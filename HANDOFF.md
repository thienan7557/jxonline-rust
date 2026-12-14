# HANDOFF — JX Online Rewrite (macOS playable build)

Tài liệu bàn giao để nghiệm thu và phát triển sâu tiếp. Viết tại HEAD `aacc2b06` (+ `4f23252c` ngay sau đó),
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
data/server        Settings/script/map của server (861 script Lua gốc)
packaging/macos    build_app.sh + Info.plist + JXOnline.icns
```

Lưu trữ: SQLite qua trait `Store` (2 impl: SqliteStore + InMemoryStore cho test).
Schema hiện tại **v4** (v3 them cột mirror JSON typed cho skills/bag/equipped/tasks/event_items —
decode fail-closed; v4 thêm bảng `personal_notes`). Mọi thay đổi trạng thái nhân vật đi qua
pattern clone-before → mutate → `commit_change` (rollback khi lưu lỗi).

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

## 5. Kiểm chứng hiện tại (tại HEAD)

- `cargo test -p client`: **81 passed**
- `cargo test -p gameserver`: **41 lib + 5 integration passed** (gồm store, protocol persistence, shop, chat, delchar, notes)
- Gate bắt buộc trước khi tuyên bố xong bất kỳ lát nào: `~/harness/gates/verify.sh .` → `PASS`
  (harness cá nhân nằm ngoài repo tại `~/harness/`; CI GitHub cũng chạy cùng bộ test)
- Mỗi lát UI đều có ảnh chụp thật 800×600 bằng client chạy thật (binary trực tiếp; script chụp
  nằm ngoài repo ở thư mục tạm của máy phát triển — xem mục 7 để tái tạo)
- Mỗi lát đều qua verifier độc lập khác họ model với bên viết; các verdict FAIL điển hình đã vá:
  click xuyên UI làm nhân vật đi bộ, mua đồ ngoài danh sách shop, gõ chat điều khiển nhân vật,
  reply thiếu terminator gây deadlock luồng mạng, vùng giới tính che nút tạo nhân vật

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

## 7. Cách phát triển sâu tiếp (gợi ý theo thứ tự giá trị)

1. **Chiều sâu gameplay từ dữ liệu gốc**: repo chứa 861 script Lua và 53 file settings (đếm qua `git ls-files`) trong
   `data/server`; boot chỉ đếm/lập chỉ mục file, script được đọc và chạy khi dùng (tham chiếu `server clone/server1`). Phần lớn quest/NPC hội thoại đã chạy qua
   lua_vm (Talk/Say/GetTask/SetTask/HaveItem/DelItem/Sale...). Việc lớn tiếp theo là rà soát các
   hàm Lua còn là stub/no-op trong `lua_vm.rs` (tìm "chưa mở" / `cb_noop`) và nối dần vào protocol.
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
