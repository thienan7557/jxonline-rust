# Báo cáo M0 + M1 + M1.1

## M0 — nền và bằng chứng

- Nền: `836762e4` (nhánh `dev`). `cargo test --workspace` PASS và `~/harness/gates/verify.sh .` PASS tại commit này (orchestrator chạy trước khi sửa).
- DB thật `data/server.sqlite*` đã backup vào thư mục tạm
  `/private/var/folders/9_/shynw6ks0bn8v276stl1h0xr0000gn/T/opencode/jx-m0-backup-836762e4`. Không ghi đè/xóa DB thật.
- Server dùng `JX_DB_PATH` (đã xác nhận: `bins/gameserver/src/main.rs` đọc biến này, file DB tạm được tạo đúng chỗ) nên ảnh chụp chạy trên DB tạm, cổng 6677, không chạm `data/server.sqlite`.
- Ảnh baseline: `out/shots/m0-baseline.png` (chụp bằng `JX_SHOT`, đăng nhập bằng `JX_AUTOPANEL` + `JX_PANEL_ACTION=select:` với tài khoản tạo trên DB tạm). `out/` nằm trong `.gitignore` nên ảnh chỉ có ở máy local, không commit.

## M1 — khóa lệnh dev sau `JX_DEV=1`

- Server (`bins/gameserver/src/listen.rs`): `addexp` và `openshop` trả `fail dev_disabled` và không áp hiệu ứng nếu env `JX_DEV` thiếu hoặc khác đúng `"1"`. `buy`/`sell` và đường `Sale` qua NPC (Lua đặt `active_sale`) không đổi.
- Client (`bins/client/src/hud_ui.rs`): F9 chỉ gửi `addexp` khi `JX_DEV=1`; thiếu cờ là no-op.
- Lưu ý: `JX_OPEN_SHOP` ở client (debug) gửi `openshop`, nên giờ cần server chạy với `JX_DEV=1`.

### Cách thử

- Tắt: `./target/debug/gameserver data/server 6666` rồi `addexp 500` / `openshop 10` → `fail dev_disabled`; client bấm F9 không có gì xảy ra.
- Bật: `JX_DEV=1 ./target/debug/gameserver data/server 6666` và `JX_DEV=1 ./target/debug/client data/client 127.0.0.1:6666` → `addexp`/`openshop`/F9 hoạt động như trước.

### Quyết định tự chọn

- Tách `command` thành `command` (đọc env `JX_DEV`) và `command_with_dev(.., dev: bool)`; test unit truyền cờ trực tiếp để tránh race env giữa các test song song. Module test shadow `command` = `command_with_dev(.., true)` để các test cũ giữ nguyên.
- Test tích hợp `protocol_persistence` chạy server như tiến trình con nên đặt env theo từng tiến trình: `start_server` mặc định `JX_DEV=1`, thêm `start_server_dev(.., false)`.
- Test duy nhất đụng env toàn cục là `dev_enabled_requires_exactly_one`, có khóa `ENV_LOCK` và khôi phục giá trị cũ.
- Client: tách `f9_add_exp(pressed, dev, next_exp)` thuần để unit test.
- `HANDOFF.md` dòng 62 (“7k+ script Lua gốc”) đã sửa ở M1.1.

### Số đếm sửa HANDOFF

- `git ls-files data/client | wc -l` = 21.836 (toàn bộ được git theo dõi; trên đĩa 21.848 file, chênh là file bị bỏ qua như `.DS_Store`).
- `.lua` dưới `data/server/script`: 861 (`git ls-files` và `find` khớp nhau); settings: 53 file qua `git ls-files data/server/settings`.
- CI: job macOS gần đây không được GitHub cấp máy, không phải lỗi code.

## M1.1 — fix-forward sau verifier

- Race cổng: gameserver nhận cổng `0`, bind xong in `listening 0.0.0.0:<cổng thực>` (listen.rs); `protocol_persistence.rs` spawn với stdout `piped`, thread đọc stdout lấy cổng thực (timeout 60s) rồi mới connect. `free_port()` đã bỏ, mọi test dùng đường start mới.
- Test Sale đường thật: `baling_smith_sale_via_real_npc_talk_without_jx_dev` (JX_DEV tắt): NPC `铁匠` Ba Lăng (`巴陵县_铁匠对话.lua`, `Sale(37)`): chưa talk → buy/sell `fail no_shop`; talk + choose 0 mở shop 37; buy trừ tiền thật, sell cộng lại; talk NPC không bán → shop đóng, buy lại `fail no_shop`. Test unit cũ đổi tên `buy_sell_not_gated_by_jx_dev_flag` (chỉ chứng minh buy/sell không bị gate).
- `active_sale` bị xóa khi đổi world/dịch chuyển: trap warp trong `move`, hội thoại `talk`/`choose` (gồm `NewWorld`/`SetPos`), `pending_warp` (hồi sinh khi chết). Test `warp_clears_active_sale` (đã kiểm: fail khi bỏ fix).
- Giới hạn còn lại: đi xa trong cùng world bằng `move` thường (không warp) vẫn giữ `active_sale` nên mua được ở xa NPC; `buy`/`sell` không kiểm khoảng cách. Chưa xử lý để giữ thay đổi tối thiểu.
