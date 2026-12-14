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

## M2.1 — nạp world 25 (唐门 / Đường Môn)

- Vấn đề: `NewWorld(25, 3982, 5235)` của NPC 唐门侍卫 ở Ba Lăng (`巴陵县_唐门弟子对话.lua`) bị từ chối vì world 25 không có trong `WorldSet.ini` và không có dữ liệu map; nhân vật đứng lại Ba Lăng.
- Thêm world 25 = `西南北区\唐门\唐门` (MapList.ini đã có sẵn `25=`): `data/server/maps/WorldSet.ini` thêm `World45=25`, `Count=46`.
- Phòng phụ 30/31/33 (火器房/武功房/会客大厅) và các map 唐门 khác (竹丝洞, 暗器房, …) **không nạp**: world 25 tự boot và đi lại được mà không cần chúng, `go()` chỉ gọi `NewWorld(25, …)`. Nạp thêm khi có script dùng tới.

### Kê khai nguồn (chỉ đọc, trích bằng `target/debug/pak-unpack` và `pak-export ground` của repo)

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server clone/server1/pak/maps.pak` (`\maps\西南北区\唐门\唐门.wor`) | `data/server/maps/西南北区/唐门/唐门.wor` | 1 | 294 B |
| Server Region_S | `server1/pak/maps.pak`, duyệt toàn bộ lưới `.wor` rect 219,142..273,183 (2310 ô), pak có 845 ô | `data/server/maps/西南北区/唐门/唐门/v_<y>/<x>_Region_S.dat` | 845 | 1.830.187 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` (`\maps\西南北区\唐门\唐门.wor`, rect 218,142..273,183) | `data/client/maps/西南北区/唐门/唐门.wor` | 1 | 305 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, cùng cách duyệt lưới, pak có 929 ô | `data/client/maps/西南北区/唐门/唐门/v_<y>/<x>_Region_C.dat` | 929 | 7.030.447 B |
| Client sprite địa hình/vật thể | pak của `Client_VLTK` (`pak-export ground`, đọc tên sprite từ Ground/BuildinObj của 929 Region_C: 181 tên, 180 có trong pak; thiếu `\system\spr\RegionTileDefault.spr` — không pak nào có) | `data/client/游戏资源/...` | 52 file **mới** (128 đã có trong repo, giữ nguyên) | 6.562.787 B |
| **Tổng** | | | **1828 file** | **15.424.020 B (≈ 15,4 MB)** |

- Quyết định về trần ~1500 file: mỗi phía riêng đều dưới trần (server 846, client 982); tổng 1828 file / 15,4 MB vì client cần Region_C riêng cho 929 ô. Dữ liệu nhỏ, chỉ riêng world 25 (không chép 866 file của 4 map phụ), không có cách rút gọn tập client mà vẫn nhìn thấy terrain. Nêu rõ để người duyệt cân nhắc.
- 128 sprite đã có trong repo mà nội dung khác bản trích từ pak (pak-export lấy pak đầu danh sách, bản repo trích lúc trước): **không ghi đè**, giữ bản repo (đã chạy đúng ở các map khác).
- Ảnh minimap `唐门24.jpg` đã có sẵn trong repo, không thêm.

### Boot / test

- Boot server (DB tạm): `worlds 46 listed, 42 loaded`; dòng `ok  world  25  slot 45  2310 regions  indoor=false  西南北区\唐门\唐门`; map nạp `world  25  845 cells  899 npcs`. Còn 4 world thiếu `.wor` như cũ (63, 64, 88, 89).
- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 46 slot, 42 loaded, thêm khẳng định world 25 ở trạng thái `Loaded`.
- Test tầng lua_vm `tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10`: nhân vật lv10 sau `go` có `warped == Some((25, 3982*32, 5235*32))` và `world/x/y` = `(25, 127424, 167520)`; giữ nguyên các khẳng định cũ (chặn dưới lv10, vào phái, chiêu 45).
- Test giao thức `faction_survives_logout_and_restart` (`tests/protocol_persistence.rs`): lần `choose 0` cuối phát `warp 25 127424 167520`; sau restart server `selectchar Hero` trả `ok Hero 25 127424 167520` (vị trí world 25 được lưu).
- Chạy thật (DB tạm `JX_DB_PATH`, cổng 0): tạo nhân vật, đặt level 10 trong DB tạm, talk 唐门侍卫 (Ba Lăng) → `choose 0` ×4 → `warp 25 127424 167520`.

### Ảnh client

- `out/shots/m2-tangmen.png` (local, `out/` đã gitignore): client vào game thấy terrain Đường Môn (tre, cầu tranh, nhãn minimap 唐门), nhân vật cấp 10.
- Cách làm: server `JX_DB_PATH=<file tạm> ./target/debug/gameserver data/server 0`; nhân vật tới Đường Môn **qua giao thức thật** như trên (không sửa trực tiếp vị trí trong DB; chỉ đặt `level=10` trong DB tạm để đủ điều kiện nhập môn); sau đó `JX_WINDOW=800x600 JX_SHOT=out/shots/m2-tangmen.png JX_AUTOLOGIN=<acct>:<pass> ./target/debug/client data/client 127.0.0.1:<cổng>`. Log client không có `missing sprite`.
