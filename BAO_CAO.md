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
- `.lua` dưới `data/server/script`: 877 (`git ls-files` và `find` khớp nhau; 861 gốc + 3 portal/xa phu + 5 của T2-1fix + 4 của T2-3a + 4 của T2-3c); settings: 53 file qua `git ls-files data/server/settings`.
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
| Client Region_C | `Client_VLTK/data/maps.pak`, cùng cách duyệt lưới (2352 ô rect 218,142..273,183), pak có 932 ô (930 trong 219..273) | `data/client/maps/西南北区/唐门/唐门/v_<y>/<x>_Region_C.dat` | 932 (929 ở `74194758` + 3 bổ sung) | 7.039.895 B |
| Client sprite địa hình/vật thể | pak của `Client_VLTK` (`pak-export ground`, đọc tên sprite từ Ground/BuildinObj của 929 Region_C đợt đầu: 181 tên, 180 có trong pak; thiếu `\system\spr\RegionTileDefault.spr` — không pak nào có; 3 ô bổ sung chỉ dùng `碧波.spr` đã có trong repo) | `data/client/游戏资源/...` | 52 file **mới** (128 đã có trong repo, giữ nguyên) | 6.562.787 B |
| **Tổng** | | | **1831 file** | **15.433.468 B (≈ 15,4 MB)** |

- Quyết định về trần ~1500 file: mỗi phía riêng đều dưới trần (server 846, client 985); tổng 1831 file / 15,4 MB vì client cần Region_C riêng cho 932 ô. Dữ liệu nhỏ, chỉ riêng world 25 (không chép 866 file của 4 map phụ), không có cách rút gọn tập client mà vẫn nhìn thấy terrain. Nêu rõ để người duyệt cân nhắc.
- 128 sprite đã có trong repo mà nội dung khác bản trích từ pak (pak-export lấy pak đầu danh sách, bản repo trích lúc trước): **không ghi đè**, giữ bản repo (đã chạy đúng ở các map khác).
- Bổ sung M2.1-fix: đợt đầu (`74194758`) thiếu 3 ô so với rect client (pak có 932 file, đợt đầu chỉ ghi 929 và số “929” trong bảng là sai): `v_158/229` (5248 B, ground thật `碧波`), `v_178/218` (2100 B), `v_181/218` (2100 B) — tổng 9.448 B. Đã duyệt lại toàn bộ 2352 ô rect, đối chiếu với repo: đúng 3 file thiếu, 929 file cũ giống hệt bản trong pak, không có file thừa. Số tổng mới: 1828 + 3 = 1831 file; 15.424.020 + 9.448 = 15.433.468 B.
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

## M2.3 — `AddItem` dạng số trao trang bị thật

- Nguyên nhân: Lua `AddItem` được đăng ký chung với `AddEventItem` (`cb_add_event_item`), nên `AddItem(0,5,0,1,0,0)` chỉ cộng vật phẩm sự kiện tên `"0"`; phần thưởng task 46 (Tiểu Ngư) và 48 (A Phương) ở Ba Lăng không bao giờ vào túi.
- Tách handler `cb_add_item` (`bins/gameserver/src/lua_vm.rs`): đối số đầu là **chuỗi** → đường event-item như cũ (không đổi hành vi); đối số đầu là **số** → trang bị thật.
- Ánh xạ tham số `AddItem(genre, detail, particular, level, series, luck)`:
  - `genre` phải bằng 0 (trang bị); khác 0 → trả 0, không thêm gì.
  - `detail`/`particular`/`level` khớp đúng cột `具体类别`/`详细类别`/`等级` của `item_catalog` (`ItemCatalog::find_template`, template đầu tiên khớp trong `settings/item/*.txt`); `series` = 0..4 (Kim/Mộc/Thủy/Hỏa/Thổ), thiếu thì 0; `luck` (đối số 6) bị bỏ qua vì `ItemInstance` chưa có trường may mắn.
  - Item được dựng bằng `make_shop_item` (quality 0, không dòng ma thuật), uid lấy từ `World::next_uid`, đẩy vào `stats.bag`; đi cùng đường lưu hiện có (`role.stats = snap.stats` rồi `commit_change`, vì `state_sig` gồm `bag`).
- Bằng chứng catalog (đọc từ `data/server/settings/item`, mã `detail` theo `equip_slots_for_detail`: 5 = giày, 7 = mũ):
  - `(0,5,0,1)` = 草鞋 (giày, req level 1) — nam; `(0,5,2,1)` = 绣鞋 — nữ. Khớp lời thoại “这双鞋是我娘做的”.
  - `(0,7,6,1)` = 布巾 — nam; `(0,7,4,1)` = 铜盔 — nữ. Khớp “这顶帽子是我自己做的”. (Việc nam nhận 布巾, nữ nhận 铜盔 là theo đúng script gốc.)
- Các dạng `AddItem(` số khác trong `data/server/script` (đều đi qua cùng đường mới, không hardcode): `(0,5,0|2,1,0,0)` giày ở Ba Lăng và 吴红梅 (Giang Tân thôn); `(0,7,6|4,1,0,0)` mũ ở A Phương và 虎子爹; `(0,0,i,2,j,l)` vũ khí cấp 2 ở 虎子 với `i=random(0,5)`, `j=random(0,4)`; còn lại là dòng comment trong 掌柜对话. Không còn lời gọi `AddItem` bằng chuỗi trong script.
- Khi không thấy template (không có trong catalog, `detail`/`series` ngoài khoảng, thiếu đối số), `genre` khác 0, hoặc không có catalog (đường `run_script` cũ dùng trong test): trả 0, không đổi trạng thái, không tạo event-item rác. Túi đầy (`BAG_CAPACITY = 30`): trả 0, không đổi túi, kèm thông báo “Hành trang đã đầy, không nhận được […]”. Thành công trả 1 và báo “Bạn nhận được […]”. Các script hiện có không dùng giá trị trả về, nên túi đầy làm mất phần thưởng nhưng task vẫn tiến (chưa có cơ chế hoàn tác).
- Test (tầng `lua_vm`, chạy trọn các script thật với Role mẫu, không DB): `baling_newbie_task_46_xiaoyu_grants_real_boots` (小渔 yes → 天王帮众 → 小渔 main, nam + nữ), `baling_newbie_task_48_afang_grants_real_helm_after_200_cash_purchase` (阿芳 yes → 沈九 trừ 200 lượng + 耳环 → 阿芳 main, nam + nữ), `add_item_dispatches_by_first_argument_type` (chuỗi vs số, genre khác 0, không thấy template, series sai, thiếu đối số, túi đầy, không có catalog). Đã kiểm: đổi đăng ký về `cb_add_event_item` thì cả ba test fail. Chưa có test qua giao thức TCP cho hai task này (chỉ biên dịch + dùng chung `run_role_script`).
- Giới hạn còn lại (lịch sử M2.3): `GetLucky()` (dùng ở 虎子, task 46 Giang Tân thôn) chưa được đăng ký trong Lua API nên script đó vẫn lỗi trước khi tới `AddItem`; ngoài phạm vi M2.3. Task 46/48 chuỗi Giang Tân thôn khác chưa được test. **Cập nhật M-additem-args:** `GetLucky` đã đăng ký (trả 0 theo `NewPlayerBaseAttribute.ini` mọi hệ `Lucky=0`, chưa có API đổi luck trong repo); chuỗi 7 script/25 call `AddItem` 5–7 args đã chạy không lỗi Lua (xem mục M-additem-args).

## M2.3-fix — túi client không cập nhật sau `AddItem` số

- Nguyên nhân: `emit_script_outcome` (`bins/gameserver/src/listen.rs`) không gửi `inv_lines()`; client chỉ thay danh sách túi khi nhận `inv_end` (lệnh `inv` chỉ chạy lúc vào game), nên "[草鞋]" xuất hiện trong hội thoại nhưng túi trên client trống tới khi đăng nhập lại. Nhặt đồ và mua shop đã gửi lại túi nên không bị.
- Sửa: thêm cờ `ScriptOutcome.bag_changed` (`lua_vm.rs`), đặt `true` ngay sau `stats.bag.push(item)` trong `cb_add_item`; `emit_script_outcome` gửi `role.stats.inv_lines()` (gồm `bag …` + `inv_end`) khi cờ bật. `DelItem`/`AddEventItem`/`HaveItem` chỉ đụng `event_items` (không phải `stats.bag`) nên không cần cờ; `cb_add_item` là điểm duy nhất trong `lua_vm.rs` sửa `stats.bag`.
- Test mới (tầng `command`, chạy `talk`/`choose` qua `run_role_script`): `newbie_task_46_reward_over_protocol_resends_bag_to_client` — chuỗi 小渔 → `choose 0` → 天王帮众 → 小渔, nam nhận 草鞋 (5,0,1) và nữ nhận 绣鞋 (5,2,1); khẳng định phản hồi bước nhận thưởng chứa `bag 0 <uid> 5 <particular> …` trước `inv_end`, và lần nói chuyện sau không gửi lại `inv_end`. Đã kiểm: tắt bước gửi `inv_lines` thì test fail.

## M2.2 — `ReturnFromPortal` (ngữ nghĩa TownPortal) + điểm quay về (schema v5) + guard `bag_changed`

### Điều tra (bằng chứng script)

- Thư mục script Đường Môn trong repo (`西南北区/唐门/**`) có 27 file, toàn trap, không có NPC. Trap duy nhất ra ngoài môn phái là `唐门to成都.lua` → `NewWorld(11, 3224, 5433)` (Thành Đô, world 11 không nạp ⇒ `cb_new_world` trả 0, nhân vật ở lại). Không trap/NPC trong repo dẫn về world 53.
- `ReturnFromPortal` chỉ có ở `Global/Station.lua:140` (`TownPortalFun`, menu “返回的地点” của 驿站车夫 Giang Tân thôn) trong repo. Tra server1 (chỉ đọc): `server1/script/西南北区/唐门/唐门/obj/西南北区-唐门-传送门1.lua` (“广场传送门1”) và `…-传送门2.lua` (“后门传送门2”) là hai **vật thể (obj)** của Đường Môn, nội dung đều chỉ có `function main(sel) ReturnFromPortal(); end;`. Đây **không** phải cửa ra về Ba Lăng: `ScriptFuns.cpp:5094` gắn `ReturnFromPortal` với `LuaReturnFromTownPortal` → `KPlayer::BackToTownPortal()` (`KPlayer.cpp:4482-4497`), chỉ dùng điểm `m_sPortalPos` (nếu `m_nTime<=0` thì không làm gì; dịch chuyển xong xoá điểm, dùng MỘT lần, và `SetFightMode(TRUE)`). `m_sPortalPos` chỉ được ghi ở `UseTownPortal()` (`KPlayer.cpp:4460-4480`, gọi từ `KItemList.cpp:1070` khi dùng 土地符 — vật phẩm về thành). `NewWorld` không bao giờ ghi điểm này. Hai obj 传送门 của Đường Môn là cửa quay lại chỗ đã dùng 土地符. Cửa ra thật của Đường Môn là trap `唐门to成都.lua` → `NewWorld(11, 3224, 5433)` (Thành Đô, world 11; nạp world 11 là lát riêng).
- `SetRevPos(25,15)` (trong `go()`) đặt điểm hồi sinh = Đường Môn (M3.1 dùng `rev_pos` khi chết); không phải điểm “về”. `SetLogoutRV` chỉ ở `missions/宋金战场pk战`, không liên quan.

### Quyết định ngữ nghĩa `ReturnFromPortal()` (hệ Station đầy đủ thuộc M4.2)

- Điểm quay về = `CharacterStats.return_pos` `(world, x, y)` (toạ độ đơn vị engine) mô phỏng `m_sPortalPos` của TownPortal. **Chỉ** đường dùng 土地符 mới ghi điểm này (chưa cài, thuộc M4.2/item-use). `NewWorld` (talk/choose/trap/script) không ghi cũng không xoá `return_pos`; `SetPos` và `pending_warp` hồi sinh cũng không đụng tới.
- `ReturnFromPortal()` (`lua_vm.rs`, `cb_return_from_portal`): nếu có điểm hợp lệ (world ≠ 0) và world đó đã nạp (`loaded_worlds`): đổi world/x/y tới điểm, đặt `outcome.warped`, xoá điểm về `(0,0,0)` ngay (dùng MỘT lần), đặt `fight_state = 1` (tương đương `SetFightMode(TRUE)`), trả 1. Ngược lại (chưa có điểm hoặc world chưa nạp) trả 0, không đổi vị trí, không xoá điểm stale, không đổi `fight_state`. Gọi lần nữa sau khi dùng là no-op.
- Ghi chú `fight_state`: `fight_state = 1` do `ReturnFromPortal` đặt bị `sync_zone_fight_state` ghi đè ngay trong CÙNG lệnh (`listen.rs` nhánh `move`/trap và nhánh `talk`/`choose`) khi điểm đến nằm trong safe zone, nên trong game thật `fight_state` về 0 ngay nếu đích là safe zone. Mức ảnh hưởng thấp: hiện chưa có đường nào ghi điểm town-portal, xử lý ở M4.2 nếu cần; lát này không sửa code sync.
- Lệch nhỏ so với gốc (đã chấp nhận): gốc không lưu `m_sPortalPos` xuống DB, bản này lưu qua relog (schema v5) nên điểm còn sau đăng nhập lại.
- Chưa cài đường ghi điểm nên trong game thật `return_pos` luôn `(0,0,0)` và hai obj 传送门 là no-op cho đến khi M4.2 nối 土地符/`TownPortalFun` (`Global/Station.lua:140`).

### Schema v5

- `characters` thêm 3 cột `return_world`, `return_x`, `return_y` (`INTEGER NOT NULL DEFAULT 0`); `PRAGMA user_version = 5`. `init_schema` (`store.rs`): nhánh 0/1/2 → lên thẳng 5 (cột v3, bảng notes v4, cột v5; thêm helper `add_missing_columns`), nhánh 3 → notes + cột v5, nhánh 4 → cột v5, 5 = no-op, khác = lỗi như cũ. `PersistedCharacter`, INSERT/SELECT/UPDATE (`save_core`), `load_role`/`persist`/tạo nhân vật (`listen.rs`), `CharacterStats.return_pos` (`player.rs`, mặc định `(0,0,0)`), `StateSig` (listen.rs) đều mang trường mới. Không có mirror JSON cho các trường này (mọi trường nhân vật là cột SQLite thường), nên không có blob cũ cần decode.
- Test migration: `sqlite_migration_v4_to_v5_adds_return_columns_and_preserves_data` (DB v4 dựng tay có đủ dữ liệu + ghi chú, kiểm cột chưa có trước migrate; sau mở: version 5, `load_character == expected` với return = 0, ghi chú còn, lưu điểm return rồi mở lại idempotent); các test cũ đổi sang chuỗi nâng cấp tới 5: `sqlite_migration_v1_to_v5`, `sqlite_migration_v3_to_v5_preserves_data` (giữ nguyên khẳng định giữ dữ liệu), `migrates_existing_v2_rows_once` (thêm round-trip return_*).

### Kích hoạt trong game

- Port 2 script obj vào repo (UTF-8 BOM, nội dung y nguyên bản gốc): `data/server/script/西南北区/唐门/唐门/obj/西南北区-唐门-传送门{1,2}.lua`.
- **Chưa kích hoạt được trong game**: server chưa có cơ chế tương tác vật thể (obj) — không có lệnh giao thức chạy script obj, và client không gửi click lên obj; obj 传送门 là vật thể trên bản đồ, không phải NPC. Mục tiêu “nói chuyện NPC trạm → về Ba Lăng” không áp dụng; cửa ra thật của Đường Môn là trap tới Thành Đô (world 11, lát riêng). Kích hoạt qua obj (và menu 驿站车夫 dùng `TownPortalFun`) thuộc M4.2.
- Bằng chứng bằng script thật:
  - `lua_vm::tests::return_from_portal_uses_only_stored_town_portal_point_once` (cả hai obj): (1) `return_pos == (0,0,0)` → portal không làm gì (`warped == None`, vị trí giữ nguyên) kể cả sau `go()`; (2) `go()` tới world 25 không ghi đè `return_pos` (role có sẵn `(77,11,22)` vẫn giữ nguyên qua NewWorld); (3) có điểm hợp lệ → portal warp đúng một lần tới điểm, `return_pos` về `(0,0,0)`, `fight_state == 1`, gọi lần nữa không đổi vị trí; điểm trỏ world chưa nạp (99) → no-op, giữ điểm và `fight_state`.
  - `listen::tests::return_from_portal_over_protocol_returns_to_baling_and_survives_relog` (lệnh `talk`/`choose`/`move`/`logout`/`login`/`selectchar`): `talk`/`choose` 唐门侍卫 → `warp 25 127424 167520`, `return_pos` (cả online lẫn DB) vẫn `(0,0,0)`; script portal gắn vào ô trap giả ở world 25 (chỉ để test) khi `return_pos == 0` → `move` không warp; đặt sẵn `return_pos = (53,50432,100864)` → `move` ra `warp 53 50432 100864`, `return_pos` xoá về `(0,0,0)` (online + DB), `fight_state == 1`; đặt `return_pos` rồi logout + login + `selectchar` → điểm còn nguyên (lưu qua relog).
  - Đã kiểm: bỏ đăng ký `ReturnFromPortal` thì cả hai test fail.

### Guard `bag_changed` (MINOR từ M2.3-fix)

- `listen.rs` nhánh trap trong `move`: nếu `outcome.bag_changed` thì gửi `role.stats.inv_lines()` (sau các `msg`, trước `warp`), đúng mẫu `emit_script_outcome`.
- `listen.rs` nhánh `OnDeath` trong `attack`: bắt `outcome.bag_changed` thành `death_bag_changed`, gửi `inv_lines()` sau `skills_end`, trước `ok attack`.
- Test đường trap: `trap_script_bag_grant_resends_bag_to_client` (listen.rs) — World mẫu với root script tạm (`\script\bag_trap.lua`: `AddItem(0,5,0,1,0,0)`) gắn vào một ô trap; `move` vào ô → phản hồi chứa `bag 0 …` trước `inv_end`; `move` lại cùng ô không gửi `inv_end`; túi role có đúng 1 món. Đã kiểm: bỏ guard trap thì test fail.
- Đường `OnDeath`: **chưa có test bao phủ** (cần NPC có script `OnDeath` giết được qua `attack` với bộ máy combat/NPC đầy đủ; `test_world()` không có); chỉ thêm guard cùng mẫu và cùng cờ.

## M3.1 — hồi sinh sau khi chết về đúng điểm đã lưu (`rev_pos`)

### Ngữ nghĩa đã chốt

- `stats.rev_pos = (rev_world, rev_index)` (`player.rs`; lưu/đọc qua cột `rev_world`/`rev_index` ở `store.rs` và `listen.rs`; mặc định `(53, 0)`). Script đặt bằng `SetRevPos(world, idx)` (`lua_vm.rs` `cb_set_rev_pos`), ví dụ `SetRevPos(25,15)` ở `巴陵县_唐门弟子对话.lua`, hoặc `SetRevPos(idx)` một tham số = world hiện tại + `idx` (sửa ở M-obj3-fix, xem cuối file).
- `rev_index` là khóa trong `\settings\RevivePos.ini`, mục `[rev_world]`: dòng `idx=x,y` (đơn vị tọa độ scene, cùng hệ với `role.x/y` và `loaded_worlds`); dòng `region=a,b` chỉ là khoảng chỉ số, bỏ qua. Nguồn đối chiếu: bản gốc `KSubWorldSet::GetRevivalPosFromId` (`original-jxonline-minhphung/shared/Core/Src/KSubWorldSet.cpp`) tra đúng `[world]` + khóa `idx`. Ví dụ: `(25,15)` → (128896,165856), `(25,16)` → (132800,163200), `(53,19)` → (52032,101696); mặc định `(53,0)` không có trong ini nên không phải điểm hồi sinh thật.
- Không cần thêm cột schema: tọa độ suy từ `RevivePos.ini` (nạp trong `build_npcs`, `combat.rs::parse_revive_points`/`register_revive_points`), không bịa tọa độ.

### Hành vi chết/hồi sinh (`combat.rs`, nhánh chết trong `tick_npcs`)

- Điểm đến = điểm đã lưu nếu thỏa cả ba: `(rev_world, rev_index)` có trong `RevivePos.ini`, `rev_world` đã nạp (`loaded_worlds`), và điểm đi được trên dữ liệu chướng ngại. Khi đó `role.world`, `role.x/y` và `pending_warp` đều đặt theo điểm này (kể cả đổi world, ví dụ chết ở map luyện với `rev_world=25` thì về Đường Môn).
- Ngược lại fallback đúng như cũ: tâm/spawn của world hiện tại (`loaded_worlds[role.world]`). Không panic với `rev_pos` lạ/chưa đặt.
- Giữ nguyên: hồi đầy sinh lực/nội lực/thể lực, `fight_state = 0`, không phạt thêm khi chết, `save_pending = true`.
- Cổng đã kiểm trên dữ liệu thật: mọi điểm trong `RevivePos.ini` thuộc world 25 và 53 đều đi được (test `real_revive_points_of_loaded_worlds_are_walkable`).

### Test (trong `combat.rs`)

- `death_warps_to_saved_revive_point_in_another_world`, `death_warps_to_saved_revive_point_in_same_world`, `death_falls_back_to_current_world_center_without_valid_revive_point` (5 trường hợp: `(53,0)`, index lạ, world chưa nạp, điểm bị chặn, `(-1,-1)`), `killed_npc_disappears_then_revives_at_spawn_after_revive_ticks`, `template_revive_ticks_never_below_minimum_for_walking_monsters`, `parse_revive_points_*`, `real_revive_pos_ini_matches_known_points`.
- Đã kiểm: vô hiệu hóa việc dùng điểm đã lưu (hành vi cũ) thì hai test `death_warps_to_saved_revive_point_*` fail; các test còn lại vẫn pass.
- Test dựng `Account` nên `pending_close` ở `listen.rs` đổi từ private sang `pub(crate)` (thay đổi duy nhất ở `listen.rs`).

### Giới hạn còn lại

- `SetRevPos(idx)` một đối số (các script rương/储物箱 như `襄阳-储物箱1.lua`: `SetRevPos(29)`): bản gốc coi là world hiện tại + `idx`. Đã sửa ở M-obj3-fix: `cb_set_rev_pos` lưu `(world hiện tại, idx)`, nên lúc chết tra được điểm trong `RevivePos.ini` thay vì rơi về fallback (xem mục M-obj3-fix cuối file).
- `rev_pos` chỉ dùng cho nhánh quái giết người; chưa có luồng chết do PK/bẫy/sự kiện khác, chưa có `SetTempRevPos`/`SetLogoutRV`.
- Đoạn trên M2.2 nói “chưa có luồng chết/hồi sinh dùng `rev_pos`” là đúng trước lát này; từ M3.1 chết do quái sẽ dùng `rev_pos`.
- Các trường lưu vẫn chỉ gồm `rev_world`/`rev_index`; điểm hồi sinh luôn là điểm cố định trong ini, không lưu tọa độ tự do.

## M4.1 — loader 6 bảng di chuyển (Station/StationPrice/WayPoint/WayPointPrice/Wharf/WharfPrice)

Chỉ loader + nạp ở boot + test; chưa cài hàm Lua di chuyển nào (thuộc M4.2). Module: `bins/gameserver/src/travel_tables.rs` (`TravelTables`), nối vào `boot.rs` (`BootReport.travel`, dòng `travel tables …` trong `print_report`); `mod travel_tables;` ở `main.rs`. Cả 6 file đã nằm sẵn trong `BOOT_FILES` (xác minh), nên dòng `ok … N rows` cũ vẫn giữ, chỉ thêm trường mới.

### Cấu trúc từng bảng (cột → trường)

| File | Cột trong file | Trường Rust | Khóa |
|---|---|---|---|
| `Station.txt` (trạm xe) | `ID`, `DESC`, `COUNT`, `SECT1..SECT4` (`map, x, y`) | `Landing { id, name, count, points: Vec<MapPoint{map_id,x,y}> }` | `ID` (`station(id)`) |
| `Wharf.txt` (bến thuyền) | cùng định dạng Station (SECT có thể dùng `，` toàn chiều rộng: id 7, 8) | `Landing` | `ID` (`wharf(id)`) |
| `WayPoint.txt` | `ID`, `DESC`, `SECT` (`map,x,y` không khoảng trắng), `FightState` | `WayPoint { id, name, point, fight_state }` | `ID` (`waypoint(id)`, `waypoints()`) |
| `StationPrice.txt` / `WharfPrice.txt` | Không có header chữ: dòng 1 = ô góc (`10`) + tên điểm đi (cột); mỗi dòng sau = tên điểm đến (hàng) + giá từ từng cột, `-1` = không có tuyến (xem M4.1-fix) | `PriceMatrix { corner, columns, rows: Vec<(tên, Vec<Option<i32>>)> }` | cặp (tên đi, tên đến); `station_fare(from_id,to_id)` / `wharf_fare` tra tên qua `Station`/`Wharf.DESC` (tên duy nhất) |
| `WayPointPrice.txt` | dòng 1 = ô góc (`1`) + 12 tên trạm (khớp `Station` id 1..12); mỗi dòng sau = nhãn điểm + 12 giá | `WayPointFares { corner, stations, rows: Vec<WayPointFareRow{label, fares: Option<Vec<i32>>}> }` | KHÔNG có khóa riêng (nhãn lặp lại, có dòng trống) → chỉ định vị theo thứ tự dòng: `waypoint_fare_by_order(waypoint_id, station_id)` |

Ghi chú định dạng thật (không ép dạng phẳng sai ngữ nghĩa):
- Ma trận giá là ma trận vuông theo tên, không phải bảng từ-đến phẳng; `-1` → `None`, không suy diễn đối xứng (tra một chiều đúng như file).
- `WayPointPrice` định vị theo thứ tự dòng vì `WayPoint.ID` là tuần tự 1..151 và bằng chứng trong dữ liệu: 6 dòng giá trống trong 151 dòng đầu trùng đúng 6 waypoint có `DESC` = `1` (ID 41–45, 48); mọi dòng có giá trùng nhãn với `WayPoint.DESC` trừ ID 3 (`秦始皇陵` ↔ `秦陵西北`). Đây là suy ra từ dữ liệu, chưa đối chiếu bản gốc C++ — M4.2 nên xác nhận khi cài.
- `Wharf` id 3 khai `COUNT=1` nhưng có 2 ô SECT: giữ cả hai trong `points`, `count` giữ giá trị khai báo, `active_points()` = `count` ô đầu. Dòng có SECT ít hơn `COUNT` hoặc SECT lỗi bị tính lỗi.
- Giá trong `WayPointPrice` thật đều là `2000`; ô góc (`10`/`10`/`1`) chưa rõ ý nghĩa (chỉ lưu `corner`).
- `Station` id 3, 7, 9, 12 có `COUNT=0` (không có điểm): vẫn là dòng hợp lệ, `points` rỗng.
- Parser bỏ dòng trống, bỏ dòng đầu (header), dòng sai định dạng → cộng `TableStats.errors` (không panic); `TravelStats::total_errors()`.

### Số dòng dữ liệu thật (đếm lại bằng lệnh)

Lệnh đếm: `iconv -f GB18030 -t UTF-8 data/server/settings/<File>.txt | tr -d '\r' | grep -c .` rồi trừ 1 dòng header.

| Bảng | Dòng khác rỗng | Dòng dữ liệu |
|---|---|---|
| Station | 16 | 15 |
| StationPrice | 16 | 15 (ma trận 15×15) |
| WayPoint | 152 | 151 |
| WayPointPrice | 160 | 159 dòng (145 có giá; 6 trống trong 151 dòng đầu + 8 dòng trống ở cuối) |
| Wharf | 9 | 8 |
| WharfPrice | 9 | 8 (ma trận 8×8) |

(`wc -l` ra 16/16/152/564/9/9: WayPointPrice còn 404 dòng chỉ có `\r`, loader bỏ qua.) Boot in `travel tables station 15 price 15 waypoint 151 waypoint-price 159 wharf 8 wharf-price 8 rows, 0 bad rows`.

### Test (`travel_tables.rs`; `boots_the_gameserver_tree` giữ xanh và thêm khẳng định 0 lỗi, 15 trạm)

- `real_tables_have_the_counted_data_rows`: hằng số 15/15/151/159(145 có giá)/8/8 và 0 lỗi — cắt dòng file dữ liệu thì fail.
- `real_row_counts_match_the_files_line_for_line`: đếm lại dòng thô của file ngay trong test và so với số dòng loader nạp.
- `real_station_and_wharf_lookups` (Ba Lăng = Station id 10 `巴陵县` tại (53,1582,3237); Station 15 có 4 điểm; Wharf 7 `天王帮` với SECT dùng `，`; Wharf 3 COUNT 1/2 điểm), `real_fares_match_the_price_files` (Station 1→2 = 20, 10→11 = 10, 10→12 = 30, 1→1 và hàng 大理府 = `None`; Wharf 1→3 = 40, 2→6 = 80), `real_waypoints_and_price_rows_line_up`, `station_counts_match_their_sections`.
- `parser_skips_header_blank_lines_and_counts_bad_rows`, `parser_tolerates_empty_and_headerless_input`: dữ liệu giả với header/dòng trống/dòng lỗi/dấu `，`/COUNT lệch.

### Chưa làm (thuộc M4.2)

- Không có hàm Lua nào (`AddStation`/`Station`/`Wharf`/`WayPoint`… giữ nguyên hiện trạng), không có luồng dịch chuyển, trừ tiền hay lưu trạm đã mở.
- Chưa rõ nghĩa ô góc của ma trận giá và `FightState` ngoài giá trị lưu thô. (M4.2 đã làm rõ: ô góc = đơn vị giá, giá = ô góc × ô giá; `FightState` = tham số `SetFightState` sau khi tới điểm waypoint.)

## M4.1-fix — sửa chiều ma trận giá, placeholder WayPointPrice

- Quy ước chiều theo C++ gốc (`original-jxonline-minhphung/server/LINUX/Core/KTaskFuns.cpp`): `GetInteger` của `KTabFile.cpp:324` là `GetInteger(nRow, nColumn, …)`. `g_GetPriceToStation` gọi `GetInteger(nNextStationId + 1, nStationId + 1)` → **hàng = điểm đến, cột = điểm đi**; `g_GetPriceToDock` (`nNextDockId + 1`, `nCurDockId + 1`) và `g_GetPriceToWayPoint` (`nWayPoint + 1`, `nStationId + 1`) cùng quy ước.
- `PriceMatrix::fare(from, to)` (`travel_tables.rs`) đã đổi sang tra cột theo `from`, hàng theo `to`; doc `PriceMatrix` và `waypoint_fare_by_order` ghi rõ hàng = đích, cột = đi. `station_fare`/`wharf_fare` giữ nguyên chữ ký (truyền `from`/`to`), không còn caller production nào khác (chỉ test).
- Cặp bất đối xứng duy nhất trong `StationPrice.txt` thật: hàng 江津村 (id 8) cột 稻香村 (id 13) = 40, hàng 稻香村 (id 13) cột 江津村 (id 8) = -1 → `station_fare(13, 8) == Some(40)`, `station_fare(8, 13) == None`. `WharfPrice.txt` đối xứng hoàn toàn; `WayPointPrice.txt` toàn ô `2000` (1740 ô có giá) nên không có cặp bất đối xứng trong dữ liệu thật — chiều được kiểm bằng test giả bất đối xứng (`A`/`B`) và đối chiếu thứ tự cột (trạm id 1..12 khớp header) / thứ tự dòng (`WayPoint.ID`). Test thật mới: `real_station_fare_uses_row_as_destination_and_column_as_origin`.
- `parse_waypoint_fares`: dòng dữ liệu lỗi (sai số ô/giá không parse được) vẫn push placeholder `WayPointFareRow { label, fares: None }` giữ đúng vị trí tuyệt đối cho các waypoint sau, đồng thời tăng `errors` như cũ; dòng trống vẫn như trước. Dữ liệu thật 0 lỗi nên số dòng/thống kê không đổi; test giả `parser_skips_header_blank_lines_and_counts_bad_rows` cập nhật kỳ vọng `waypoint_prices` rows 3 → 4 (`Q` placeholder ở dòng 3, `R` vẫn dòng 4).

## P0-tool — công cụ quét manifest full-parity

- Công cụ: `scripts/parity/scan.py` (Python stdlib, hướng dẫn và danh sách heuristic ở `scripts/parity/README.md`). CSV đã commit: `data/parity/scripts.csv`, `functions.csv`, `settings.csv`, `worlds.csv`.
- Chạy lại: `JX_SERVER1_ROOT=<server1> JX_CLIENT_VLTK_ROOT=<Client_VLTK> python3 scripts/parity/scan.py` (khoảng 12 giây). Thiếu biến thì cảnh báo và thoát mã 2; `--skip-external` chỉ quét phía repo (ghi vào `data/parity/repo-only/`, không commit). Phía repo đọc qua git blob `HEAD`, phía server1/client chỉ đọc; không mở `accounts.txt`, không chạy binary, CSV không chứa nội dung file.
- Số dòng dữ liệu (chưa tính hàng tiêu đề): `scripts.csv` 7239, `functions.csv` 5292, `settings.csv` 2194, `worlds.csv` 995. Hàm `engine_missing` 1121 (cao 711, trung 350, thấp 60). Script theo tier: T1 258, T2 1689, T3 231, T4 132, T5 174, T6 4755.
- Tái lập: chạy hai lần liên tiếp cho md5 giống nhau cả bốn CSV; sau commit chạy lại, `git status data/parity` sạch.
- Kiểm blocklist: `python3 scripts/parity/scan.py --check-blocklist` trên 38418 file được theo dõi: HIT 0. Một cảnh báo trùng tên, `data/client/settings/ServerList.ini` (file client gốc đã có từ commit `7183c4e8`, không phải của server1), để nguyên.

### 10 quyết định đã chốt (orchestrator)

1. Một map dùng chung dữ liệu cho nhiều id: 995 id MapList trỏ vào 324 đường dẫn map (`worlds.csv` `variant_of`/`decision=share-data`).
2. C1: giữ mã hoá của script repo (không chuyển hàng loạt).
3. C2: giữ `Skills.txt` của repo cho chiêu 43–48.
4. Catalog đóng băng ở tier 1.
5. Cắt hook event (`event/ vng_event/ activitysys/` trong tier 1): thẻ `tier1-side`, decision `adapt`.
6. Thành Đô và 剑阁 vào T2: thẻ `chengdu-jiange-t2`.
7. File port mới là UTF-8 có BOM; script gốc của repo giữ mã, thêm overlay vi.
8. `ExtPoint`/relay dùng bản giả local, ExtPoint khoá bằng `JX_DEV`; GM chỉ khi `JX_DEV`; `DynamicExecute` giới hạn thư mục script.
9. Loại `execute`/`exit` (policy `exclude`).
10. Công cụ Python và CSV được commit; state ưu tiên JSON tasks.

### Lưu ý cho cổng duyệt

- Tier map của công cụ khác prototype planner ở 52 map hầm/mê cung (prototype đọc sai `levels.txt` nên tụt về T2/T3; công cụ dùng đúng cấp `NormalDropRate`) và 2 map Thành Đô/剑阁 (T1 → T2 theo quyết định 6).
- `functions.csv` 5292 tên và `engine_missing` 1121, hơn kém prototype 5 và 1 vì không mở `npcinfo.lua`, `worldrank/`.
- Còn heuristic: độ tin cậy hàm `medium/low`, `refs` của settings (không bắt đường dẫn ghép động), `test_ref` (khớp từ khoá), `tier1-side` (theo thư mục và `Include`), `task47-obj`/`wine-timer`/`songjin-pk` (theo đường dẫn hoặc `GetTask(47)`).

## P0fix — chốt chặn đọc file và tách nhãn hook T1

- `scripts/parity/scan.py`: thêm `contained_real(base, rel)` — từ chối NUL/đường dẫn tuyệt đối/mọi thành phần `..`, lấy `os.path.realpath` của đích và bắt buộc nằm trong realpath của gốc; mọi đường đọc file server1 đi qua một wrapper duy nhất `Server1.read()` → `_guard()`: chỉ cho phép cây `script/`, `settings/` và các file index `maps/worldset.ini`, `pak/maps.pak.txt`, `settings/maplist.ini`; với `script/`/`settings/` kiểm tra đích thật nằm trong realpath đúng cây con; kiểm tra blocklist trên đường dẫn thật sau khi giải symlink (symlink `script/evil.lua -> ../accounts.txt` bị chặn). Đường `settings/**` trước đây `open()` trực tiếp nay dùng `s1.read()`; đường đọc `Client_VLTK/data/*.pak` kiểm tra containment bằng `contained_real`.
- Test guard độc lập: `scripts/parity/test_scan.py` (unittest, cây giả trong thư mục tạm, tự dọn, skip rõ ràng nếu OS không tạo được symlink): đọc `script/ok.lua` được; `script/../accounts.txt` bị từ chối; symlink `script/evil.lua -> ../accounts.txt` và `settings/evil.ini -> ../accounts.txt` bị từ chối; symlink trỏ tới tên blocklist trong cùng cây (`script/alias.lua -> accounts.txt`) bị từ chối; `contained_real` chặn đường thoát gốc client. Không mở `accounts.txt` thật của server1; 6/6 test qua.
- Tách nhãn heuristic: file tự nằm trong thư mục event/activity (`HOOK_TOPS`) vẫn `backlog_tag=tier1-side`; script T1 lõi chỉ `Include` event đổi sang `backlog_tag=tier1-event-hook`, decision giữ `adapt`. Các thẻ `task47-obj`/`wine-timer`/`songjin-pk` giữ nguyên.
- CSV tái sinh hai lần cho md5 giống hệt từng file; `git diff data/parity/` chỉ còn 11 dòng `scripts.csv` đổi `backlog_tag` từ `tier1-side` sang `tier1-event-hook` (gồm `tmnpc01`–`04`, `tmnpc07`, `dailogsys/dailog.lua`, `global/map_helper.lua`, `task/150skilltask/g_task.lua`, `task/newtask/master/extent_prize.lua`, `task/partner/task_award.lua`, `vng_lib/bittask_lib.lua`), không đổi decision/tier.
- `--check-blocklist`: 38425 file được theo dõi, HIT=0 ở `data/server`, WARN duy nhất `data/client/settings/ServerList.ini` như cũ.

## M6.3 — sửa tên bản đồ bị minimap che

- Nguyên nhân: entity `MinimapTitle` (`bins/client/src/minimap.rs`, spawn ở dòng 288-300) đặt `Absolute` tại `(left 2, top 1)` rộng `112x14` bên trong `MinimapRoot`, trùng đúng vùng khung bản đồ `MinimapViewport` ở `(left 1, top 1)` rộng `128x128` (`minimap.rs:360-370`). Ở chế độ thu gọn chữ nằm đè lên ảnh minimap/vùng khung che; ở chế độ mở rộng viewport được đổi sang `Relative` và chiếm trọn cột giữa, title vẫn `Absolute (2,1)` nên bị bản đồ mở rộng phủ/lẫn vào nền.
- Sửa: chỉ đổi neo/z-layout của title, giữ nguyên chuỗi `title_str` (tên map + tọa độ/hover) và vòng cập nhật cũ. `sync_minimap_ui` mở rộng query title thành `(&mut Text, &mut Node)` (`minimap.rs:656-671`) rồi đặt vị trí theo mode (`minimap.rs:843-858`):
  - Thu gọn: `Absolute`, `left 0`, `top 144`, `width 130`, căn giữa — nằm ngay dưới khối minimap thu gọn (khối cao 144px, gồm hàng tọa độ/nút ở top 129), không đè hộp 128px.
  - Mở rộng: `Relative`, bỏ `left/top`, rộng bằng `vp_w` — title là con đầu tiên trong cột flex của root, tách hàng riêng phía trên bản đồ mở rộng, không bị viewport phủ.
- Test: `cargo test -p client` 82/82 pass (không thêm test mới vì chỉ đổi thuộc tính layout Node, không tách hàm tính toán mới).
- Ảnh (local, `out/` đã gitignore, không commit; server DB tạm `JX_DB_PATH`, cổng 0, client `JX_AUTOLOGIN=test01:test1234`, nhân vật `TestHero` ở Ba Lăng):
  - `out/shots/m6-minimap-title.png` — 800x600, minimap thu gọn, chuỗi `Ba Lăng Huyện` hiện đầy đủ ngay dưới hộp minimap (cùng hàng tọa độ `516, 1021` phía trên).
  - `out/shots/m6-minimap-title-expanded.png` — 800x600, chế độ mở rộng, chuỗi `Bản đồ · Ba Lăng Huyện (516, 1021)` nằm trên khung bản đồ, không bị che.
  - Ghi chú chụp: màn hình máy đang khóa nên `JX_SHOT` mặc định (surface cửa sổ) ra ảnh đen; đã chụp bằng camera render-target tạm thời (hook local, đã khôi phục `main.rs`, không nằm trong commit) để lấy đúng frame render của client thật.

## M3.2 — test giao thức đầu-cuối vòng luyện cấp 1–20

### Test mới

- `leveling_loop_kill_loot_equip_stats_and_relog` trong `bins/gameserver/tests/protocol_persistence.rs` (chỉ thêm test + helper, không sửa test cũ, không sửa production code).
- Server chạy tiến trình con cổng 0, DB tạm `JX_DB_PATH` qua `fixture("leveling")` + `start_server_dev(.., false)` (`JX_DEV` bị bỏ khỏi env): không dùng `addexp`/`JX_DEV` cho EXP; không chạm `data/server.sqlite`, không mở `accounts.txt`, không chạy binary server clone.

### Quái mẫu và drop table

- Bãi quái Ba Lăng: nhân vật mới bắt đầu `53 50432 100864`, đi đúng đường test mẫu hiện có: `move 51456 98816` → `move 52148 97217` (2 lệnh, mỗi lệnh trong hạn `|dx|<=1200`, `|dy|<=2400`; test assert `ok move` và `fight=1` ngoài khu an toàn).
- Quái mẫu: 梅花鹿 (hươu) quanh `(52148,97217)`, lv 1–5, `Kind=0`; test còn chọn 白猪/金猫 lv≤5 khi cần. Dòng `NpcS.txt` của 梅花鹿 (row 44) có `DropRateFile=\settings\item\npcdroprate.ini` nên `has_drops=true`; trong `NpcS.txt` 203/252 dòng quái có `DropRateFile` (196 `ncdroprate.ini` + 7 `armydroprate.ini`), 梅花鹿/白猪/金猫 đều thuộc nhóm này.
- Đường rơi thực tế (`listen.rs` nhánh `CombatStep::Kill` + `item.rs`): mỗi quái `has_drops` luôn rơi tiền (`roll_money_drop`), và `roll_equip_drop(npc_level, uid, seed)` rơi trang bị xác suất 65% (`splitmix(seed ^ ...) % 100 < 65`); pool là template có `item.level <= max_lv` với `max_lv=((npc_level+9)/10).clamp(1,5)`. Với quái lv 1–5 → `max_lv=1`: catalog `data/server/settings/item/*.txt` có 50 template level 1, trong đó 30 mặc được bởi nam lv1 (`req_level<=1`, `req_sex=None/0`), 27 món có thuộc tính nền (`defense>0` hoặc `min_dmg/max_dmg>0`, gồm vũ khí/áo/giày/đai/mũ/bao tay); 3 món còn lại là nhẫn/dây chuyền/ngọc bội không có chỉ số nền nên test không chọn làm món trang bị để khẳng định.
- Test lặp giết tối đa 60 lần (sleep 60ms khi `miss`, tối đa 10s/quái) cho tới khi có ít nhất 1 món mặc được + có ít nhất 1 món khác trong túi. Lần chạy local (thuần deterministic theo tick frame): **2 lần giết**, món đầu rơi ở lần giết 1 (`uid=4`, 草鞋, detail=5).

### Chuỗi lệnh và khẳng định

- `register` → `login` → `createchar Hero` → `selectchar Hero` (male, series 木=1, lv1). `stats`: `level=1 exp=0 cash=0`; sau 2 lệnh `move` → `fight=1`.
- Vòng `attack <npc_id>` lặp tới khi dòng `kill <id> <gained> <levels>` xuất hiện. Trước/sau lần giết đầu: `stats` qua `stat_line` cho `exp 0 → 45` (level giữ 1, khớp `gained=45` từ dòng `kill`), `gained>0`, không gọi `addexp`.
- Rơi đồ: sau mỗi kill, `npcs <x> <y> 600 1200` liệt kê `drop <id> ... item ... <name>`; test khẳng định có dòng `drop` item trên đất rồi `pickup <drop_id>` → phản hồi chứa `bag ...` với `uid` mới; `inv` có món đó trong túi.
- Đối chiếu catalog: test đọc `data/server/settings/item/{meleeweapon,rangeweapon,armor,ring,amulet,boot,belt,helm,cuff,pendant}.txt` bằng `jx_data::DataRoot`/`TabFile` (GBK decode sẵn) và dựng lại đúng logic loader: `detail` (`具体类别`), `particular` (`详细类别`), `level` (`等级`), `req_level` (`需求属性*类型=36`, mặc định 1 nếu level<=1), `req_sex` (`类型=38`, 0=Nam/1=Nữ/None), min/max damage/defense từ `基础属性*类型` 28/29/30. Mỗi món nhặt được assert khớp template (kể cả `req_level` sau khi giảm bởi dòng ma thuật `42` và `quality`: 0 nếu `magic=none`, 1 nếu có ma thuật). Khi giết có thể rơi xen món nữ/`req_level>1` (ví dụ 牛皮靴 req_level 3, 女式防具); test vẫn nhặt vào túi nhưng chỉ chọn món mặc được (req_level <= level hiện tại, req_sex Nam/None) để trang bị.
- Trang bị: `equip <uid>` → dòng `eq <slot> ...` và `stat` trong phản hồi; assert item `eq` khớp item vừa nhặt và khớp template. Tính chỉ số kỳ vọng từ template + các dòng ma thuật *đang active* theo `active_count` trong dòng `eq`:
  - Áo/giày/đai/mũ/bao tay (`detail 2,5,6,7,8`, `template.defense>0`): `def = (dex + dex_b)/4 + (template.defense*(100+def_pct)+50)/100` (attr 98/150).
  - Vũ khí (`detail 0,1`, `min_dmg/max_dmg>0`): `dmg = (str+str_b)/5 + 1 + (min_dmg*(100+dmg_pct)+50)/100 + flat_dmg` và `dmgmax` tương tự với `max_dmg.max(min_dmg)` (attr 97/121..125/126).
  - Assert `stat_line` sau trang bị đúng công thức và chỉ số tương ứng tăng (`def` hoặc `dmgmax` tăng so với trước equip). Lần chạy local chọn 草鞋 (template `defense=7`, không có ma thuật ảnh hưởng def): **`def 8 → 15`**.
- Bền vững: trước `quit`, assert `inv` có đúng 1 dòng `eq` (uid chọn) và >=1 dòng `bag` (món thứ hai). `quit` → dựng server mới trên cùng DB tạm (`JX_DB_PATH`), `login` → `selectchar Hero` (world 53). `inv` sau relog có tập dòng `eq` và `bag` **giống hệt** trước khi quit; các trường `stat_line` ổn định (`series level exp next str dex vit eng attr spoint ws rs dmg dmgmax ar def rphy rcold rlight rfire rpois sex faction cash hpmax mpmax spmax`) **giữ nguyên** (riêng hp/mp/sp hiện tại và run/sit/fight không so vì có thể đổi theo tick/relog).

### Điểm gãy / ghi chú

- Không phát hiện điểm gãy rơi/nhặt/trang bị/stat_line trên tuyến 1–20: không sửa `combat.rs`, không sửa `listen.rs`/`lua_vm.rs`/script Đường Môn.
- Dữ liệu drop hiện tại: pool rơi trang bị lọc theo `template.level` chứ không lọc `req_sex`/`req_level`, nên quái lv1–5 có thể rơi đồ nữ hoặc `牛皮靴` (req_level 3) không mặc được ở lv1; test xử lý bằng cách tiếp tục vòng lặp giết có giới hạn (không phải bug chặn tuyến, ghi lại để quyết định sau nếu muốn sửa pool).
- Nhánh assert vũ khí (`detail 0/1`) đã cài trong test nhưng các lần chạy local hiện đều rơi 草鞋 (do RNG drop neo theo frame tick ổn định); nhánh `detail 2/5/6/7/8` đã được chạy thực tế.
- Test mới chạy xanh: `cargo test -p gameserver --test protocol_persistence leveling_loop_kill_loot_equip_stats_and_relog` (pass 10/10 lần chạy lặp local); toàn bộ `protocol_persistence` 8/8 pass.
- Gate `~/harness/gates/verify.sh .` chạy ở bước riêng sau khi hoàn tất; cây làm việc đang có thay đổi dở của worker M2.2/M2.4 ở `listen.rs`, `lua_vm.rs`, `巴陵县_唐门弟子对话.lua` (không stage/commit bởi lát này).

## M3.2-fix — khẳng định độc lập cho test luyện cấp

- Chỉ sửa `bins/gameserver/tests/protocol_persistence.rs` (test `leveling_loop_kill_loot_equip_stats_and_relog` + helper) và mục này trong `BAO_CAO.md`; không sửa production code, không sửa test cũ.
- **Delta stat độc lập** (giữ nguyên assert công thức `expected_def`/`expected_min`/`expected_max` làm lớp phủ thứ hai):
  - Armor-like (`detail 2|5|6|7|8`): khi `dex_b == 0 && def_pct == 0`, `assert_eq!(after_def - before_def, tpl.defense)` (`protocol_persistence.rs:1346-1357`). Lần chạy local: 草鞋, `template_def=7`, `def=8->15`, `armor_delta=7` (nhánh assert đã chạy).
  - Weapon (`detail 0|1`): khi `str_b == 0 && dmg_pct == 0 && flat_dmg == 0`, assert delta min `== tpl.min_dmg` và delta max `== tpl.max_dmg.max(tpl.min_dmg)` (`protocol_persistence.rs:1391-1410`). Các lần chạy local đều rơi 草鞋 nên nhánh weapon chưa chạy thực tế.
  - Khi magic khác 0 ở thuộc tính tương ứng thì không assert delta (giữ nhánh công thức như cũ).
- **EXP tuyệt đối**: `NpcS.txt` không có cột exp thành phẩm; dòng 梅花鹿 có `ExpParam=100` (cột thật `ExpParam`, kèm `ExpParam1/2/3` cho script `standard.lua`). Test đọc `data/server/settings/NpcS.txt` bằng `jx_data::DataRoot`/`TabFile`, lấy `ExpParam` của dòng 梅花鹿 (`load_npc_exp_param`), rồi tính `expected_exp = ExpParam * (5*level+40) / 100` theo `standard.lua` (`GetExp(level<=10)=5*level+40`), nên level 1 = 45. Khi lần giết đầu là 梅花鹿: assert level giữ nguyên và `exp = exp_before + expected_exp`, cùng assert `exp_after == 45` cho level 1 (`protocol_persistence.rs:1161-1176`). Lần chạy local: `first_kill monster=梅花鹿 level=1 exp=0->45 gained=45`. Nếu lần giết đầu là quái khác thì giữ kiểm tra qua `gained` như cũ; log `M3.2: first_kill monster=... level=...` ghi rõ quái đã giết.
- **CHECK relog hp/mp/sp**: sau `quit` (server ghi DB đồng bộ trong `close_session`) query `characters` bằng `rusqlite` lấy `life,life_max,mana,mana_max,stamina,stamina_max` (`load_character_vitals`, `protocol_persistence.rs:959-977`), rồi so với `hp/mp/sp` sau relog. Biên trên tính từ thời gian quan sát thực tế từ sau `selectchar` tới khi `stats` trả về: `frames = elapsed_ms/55 + 2`, `tick_regen` mỗi 20 frame (`+1+hp/mp_regen`), `tick_update` mỗi 10 frame (`+2` stamina đứng), cộng regen của ma thuật món đang mặc và +2 frame/tick slack; biên dưới là giá trị đã lưu trong DB (`protocol_persistence.rs:1521-1555`). Lần chạy local: DB `life=41/41 mana=38/38 stamina=100/100`, sau relog `hp=41 mp=38 sp=100`, `elapsed_ms=0`, đều nằm biên. Giới hạn: biên dựa trên wall-clock và giả định sau relog nhân vật ở trạng thái đứng (load mặc định `MoveState::Stand`), không hồi phục khi đang combat; nếu `stats` chậm bất thường thì biên nới theo thời gian nhưng vẫn chặn trên theo `saved_max`.
- Kiểm tra: test mới chạy lặp 3 lần liên tiếp đều pass (2.40s/2.34s/2.35s, cùng nhánh: 梅花鹿 lv1, 草鞋 armor delta 7, DB vitals ổn định); `cargo test -p gameserver --test protocol_persistence` 8/8 pass. Gate `~/harness/gates/verify.sh .` chạy ở bước riêng; cây làm việc vẫn có thay đổi dở của worker M2.2/M2.4 ở `listen.rs`, `lua_vm.rs`, `巴陵县_唐门弟子对话.lua` (không stage/commit bởi lát này).

## M3.2-fix2 — sửa trần vital theo max thực và mở rộng EXP oracle

- Chỉ sửa `bins/gameserver/tests/protocol_persistence.rs` (test `leveling_loop_kill_loot_equip_stats_and_relog` + helper `load_character_vitals`) và mục này trong `BAO_CAO.md`; không sửa production code, không chạm `listen.rs`/`lua_vm.rs`/script Đường Môn.
- **Nguyên nhân trần DB sai**: `listen.rs` snapshot trừ equip bonus cộng-max khỏi `life_max/mana_max/stamina_max` trước khi lưu DB, còn `load_role` cộng lại bonus khi recalc. Vì vậy max trong DB chỉ là max gốc chưa gồm trang bị (thuộc tính magic 85/89/93/99 rất phổ biến ở đồ lv1). Khi món đang mặc cộng max, giá trị sau relog có thể vượt max DB (kể cả giá trị lưu lúc quit), làm `lo > hi` hoặc fail giả nếu có regen tick. Lần chạy local trước đây rơi 草鞋 không có magic cộng max, `elapsed_ms=0` nên không chạm lỗi này.
- **Cách sửa**: bỏ trần theo max DB khỏi `check`; biên trên giờ là `min(saved + allow, actual_max)` với `actual_max` lấy từ `hpmax/mpmax/spmax` của `stats_after` (đã được assert không đổi qua relog ở đoạn trên), biên dưới vẫn là giá trị lưu DB (`life/mana/stamina`), giữ nguyên cơ chế `allow` theo frames/regen (`protocol_persistence.rs:1516-1550`). `load_character_vitals` thu gọn chỉ còn query `life, mana, stamina` (`protocol_persistence.rs:959-967`) vì các cột max DB không còn nơi dùng.
- **EXP oracle mở rộng**: đã kiểm `data/server/settings/NpcS.txt` (giải mã GBK): cả 梅花鹿, 白猪 (row 45), 金猫 (row 33) đều có `ExpParam=100`, `LevelScript=\script\npclevelscript\standard.lua`. Test giờ assert lần kill đầu thuộc đúng ba quái này (quái khác fail rõ bằng `assert!` kèm tên quái), rồi đọc `ExpParam` động theo `kill_name` (`load_npc_exp_param`) và tính `expected_exp = ExpParam * (5*level+40) / 100`, assert `exp_after == exp_before + expected_exp` (và `== 45` khi level 1) (`protocol_persistence.rs:1143-1169`). Ba lần chạy local đều gặp `梅花鹿` lv1.
- **Kiểm tra**: 3 lần chạy lặp test riêng đều pass (2.37s/2.34s/2.35s, `first_kill=梅花鹿 lv1`, `relog_vitals db_hp=41 after_hp=41/53`, `db_mp=38 after_mp=38/38`, `db_sp=100 after_sp=100/100`, `elapsed_ms=0`); `cargo test -p gameserver --test protocol_persistence` 8/8 pass. Gate `~/harness/gates/verify.sh .` chạy ở bước riêng trên cây còn thay đổi dở của worker M2.2/M2.4 (`listen.rs`, `lua_vm.rs`, script Đường Môn — không stage/commit bởi lát này).

## M2.5-foundation — nền Việt hoá (overlay + TCVN3→Unicode, chưa nối hội thoại)

- **Module**: `bins/gameserver/src/vi_overlay.rs` (mới), `mod vi_overlay;` trong `main.rs`.
- **Bộ chuyển TCVN3**: `tcvn3_to_unicode(&[u8]) -> String`. Bảng 74 cặp byte→ký tự lấy theo `Claude outputs/KE_HOACH_OPENCODE.md` và `scripts/parity/scan.py::T3` (prose “62 byte/62 ký tự” trong đề bài là nhầm; danh sách đích paste thiếu 5 ký tự `ổỗốộờ`; bảng đầy đủ 74/74 khớp khi giải mã thử dữ liệu TCVN3 thật trong `Client_VLTK/settings/maplist.ini`). Byte ASCII giữ nguyên; byte ngoài bảng (ví dụ lead GBK) giữ dạng Latin-1 theo byte (`u8 as char`) để không mất dữ liệu. Test kiểm toàn bảng bằng danh sách byte + chuỗi đích viết độc lập trong test (74/74), ASCII passthrough, byte lạ Latin-1.
- **Loader overlay**: `ViOverlay::load(&DataRoot)`, `load_from_path`, `parse`, `len`, `keys`, `translate`. File UTF-8 TSV mỗi dòng `chuỗi_gốc<TAB>chuỗi_dịch`; bỏ dòng trống/dòng bắt đầu `#`; dòng thiếu tab hoặc khóa rỗng bị bỏ qua. Đường dẫn: env `JX_VI_OVERLAY` nếu đặt (không rỗng), ngược lại `<data_root>/../vi/overlay.tsv` (với `data/server` là `data/vi/overlay.tsv`). Thiếu file → overlay rỗng, boot không lỗi. `translate` quét trái→phải, ưu tiên khóa dài nhất khớp tại vị trí hiện tại, không dịch lại phần bản dịch vừa chèn, không khớp trả nguyên văn.
- **Dữ liệu khởi tạo**: `data/vi/overlay.tsv` — **46 mục**, toàn chuỗi hiển thị thật trích từ 5 script GB18030: `两湖区/巴陵县/npc/巴陵县_唐门弟子对话.lua`, `两湖区/巴陵县/npc/巴陵县_铁匠对话.lua`, `西南北区/江津村/职能npc/西南北区--江津村-唐门弟子对话.lua`, `西南北区/江津村/职能npc/西南北区--江津村-铁匠对话.lua`, `西南北区/江津村/职能npc/江津村武师.lua` (lời chào/lựa chọn thoại Đường Môn thị vệ, thợ rèn, võ sư). Không dịch định danh (tên phái/faction `唐门`, callback `/yes` `/no` `/go`, đường dẫn, map/sprite/tên hàm); các lựa chọn giữ hậu tố callback (`Gia nhập/yes`…). Test xác nhận mọi khóa đều có nguyên văn trong các script đã chọn sau khi giải mã GB18030.
- **Boot**: `boot()` gọi `ViOverlay::load(root)` và trả trong `BootReport.vi_overlay` (giữ nguyên mọi trường/khẳng định cũ; `boots_the_gameserver_tree` chỉ thêm assert `vi_overlay.len() > 0`); `print_report` in dòng `vi overlay 46 entries` sau dòng travel. Chạy thử server với DB tạm (`JX_DB_PATH` file tạm, cổng 0): có file → `vi overlay 46 entries`, `JX_VI_OVERLAY` trỏ file không tồn tại → `vi overlay 0 entries`, cả hai `boot finished`, `tables 55 loaded, 0 missing`.
- **Test**: `cargo test -p gameserver vi_overlay` 6/6 pass (`tcvn3_table_maps_every_byte_exactly`, `tcvn3_passes_ascii_and_keeps_unknown_bytes_as_latin1`, `translate_prefers_longest_key_and_keeps_unknown_text`, `overlay_translations_are_not_retranslated`, `overlay_path_uses_env_override_or_data_root_parent`, `real_overlay_and_keys_in_repository_scripts`); `boots_the_gameserver_tree` pass.
- **Chưa làm / lát sau**: chưa nối `translate` vào emit hội thoại (`Say`/`Talk`/`Msg2Player`) trong `listen.rs`/`lua_vm.rs` — thuộc lát wiring sau khi M2.2/M2.4 land. Module hiện để `#![allow(dead_code)]` tạm cho `translate`/`tcvn3_to_unicode`; sẽ bỏ allow khi wiring. Không chạm DB thật, không sửa `listen.rs`/`lua_vm.rs`/script Đường Môn.

## M2.5-wiring — nối overlay Việt hoá vào hội thoại server

- **Plumbing**: `ViOverlay` nằm trong `PlayerTables.vi: Arc<ViOverlay>` (`player.rs:62`, nạp ở `PlayerTables::load` `player.rs:142`, cùng chỗ với `travel`). Mọi đường `run_script_with_items` đã nhận `&PlayerTables` nên **không đổi chữ ký hàm nào, 0 caller phải sửa**. `BootReport.vi_overlay` và dòng log `vi overlay N entries` giữ nguyên (nạp thêm một lần cho báo cáo boot). `JX_VI_OVERLAY` và mặc định `<data_root>/../vi/overlay.tsv` không đổi. Thiếu file/overlay rỗng → `translate` trả nguyên văn, `get` trả `None` → hành vi cũ từng byte (test `overlay_translates_say_text_options_talk_pages_and_messages` chạy lần đầu với `ViOverlay::default()` để chứng minh).
- **Điểm áp dụng** (tất cả ở `lua_vm.rs`, không rải ở `listen.rs`):
  - `cb_say` nội dung chính: `ctx.tables.vi.translate` toàn văn (`lua_vm.rs:540`).
  - `cb_say` option: `translate_option` (`lua_vm.rs:520`, gọi ở `:553`, `:562`).
  - `cb_talk` từng trang: `translate` (`lua_vm.rs:582`), callback giữ nguyên.
  - `cb_msg2player`: `translate` trước khi đẩy vào `outcome.messages` (`lua_vm.rs:594`). Các message server tự sinh (`refund_prepaid`, hành trang đầy, rương…) đã là tiếng Việt nên không qua overlay. `listen.rs` emit `outcome.messages`/`dlg_text`/`dlg_opt` như cũ (trap, OnDeath, choose đều đi qua cùng `run_script_with_items` nên tự được dịch).
- **Phương án option (đã chọn): khớp-toàn-cụm-trước-rồi-mới-tách, có chốt callback.** Với option thô `raw`: (1) nếu overlay có khóa chính xác `raw` (dạng seed `加入/yes`) và bản dịch tách ra có callback **y hệt** callback gốc thì dùng nhãn của bản dịch; (2) ngược lại tách `label/callback` trước rồi `translate(label)`; nếu bản dịch nhãn chứa `/` thì giữ nhãn gốc (tránh vỡ tách). Callback luôn là chuỗi gốc sau `/`, không bao giờ lấy từ bản dịch. Phương thức mới `ViOverlay::get(&str)` tra khóa chính xác. Cả khóa dạng cụm (`加入/yes`) lẫn chỉ-nhãn (`opt1`) đều dịch được; test kiểm cả hai, cộng ca bản dịch đổi callback (bị từ chối → giữ nhãn gốc) và nhãn dịch chứa `/`.
- **Tên NPC trong phản hồi talk**: giao thức `talk` hiện không có trường tên NPC (chỉ `dlg_text`/`dlg_opt`, tên nằm trong chính lời thoại như `唐门侍卫：…` đã được dịch cả câu). Tên NPC chỉ xuất hiện trong dòng `msg Đánh bại {npc_name}…` của combat (tên Hán từ NpcS.txt, chưa có khóa overlay) — để nguyên, thuộc lát dịch tên NPC sau.
- **`Say(<số>)` (Station.lua `Say(13962…13969)`) — KHÔNG nối, giữ hiện số thô.** Điều tra: duy nhất `data/server/script/Global/Station.lua` dùng `Say(<số>)` (13962–13969, dòng 30/32/56/58/84/113/115/135); không có bảng id→text trong `data/server`. Bảng tồn tại ở `data/client/settings/StringResource.txt` (GBK, `ID<TAB>STRING`, 4034 dòng, CRLF) nhưng id **lệch ngữ cảnh**: 13962 = `玩家：多谢神医指点！`, 13963 = `渔民：…`, 13964/13965 = chủ tiệm tạp hoá, 13966 = `杂货店老板：莲子…`, 13969 = `车夫：外边可乱得很，象你这般弱不禁风…`; chỉ 13968 (`你要坐车去哪里？`) và 13970 (`有了钱再来坐车吧。`) khớp lời xa phu. Nạp bảng này sẽ hiện sai thoại (ví dụ "Cảm ơn thần y" thay cho "chưa có điểm dừng"), tệ hơn hiện số, nên không nạp (đã thử loader `StringTable` + test, gỡ trước commit). Server1 (`server clone/server1/settings/stringresource.txt`, TCVN3, `13969` = `§õng lo! Ta sÏ ®i t×m l¹i cho muéi!`) cũng lệch, và `server1/script/global/station.lua` đã thay các `Say(<số>)` bằng chuỗi TCVN3 viết thẳng (dòng 107/109/132/134/162/190/192/219) — hướng đúng cho lát sau: bảng 8 id→câu suy ra từ vị trí trong Station.lua (không từ id bảng) rồi qua `tcvn3_to_unicode`. Hành vi hiện tại giữ nguyên: test `baling_driver_without_money_or_landing…` vẫn khẳng định `dlg_text 13969`.
- **`#![allow(dead_code)]`**: đã gỡ khỏi module; chỉ còn `#[allow(dead_code)]` trên `tcvn3_to_unicode` (chưa có caller production, sẽ dùng khi port script TCVN3 ở các tier sau); `ViOverlay::keys`/`is_empty` chuyển `#[cfg(test)]`.
- **Test**: mới `lua_vm::tests::overlay_translates_say_text_options_talk_pages_and_messages` (a: văn bản chính, b: option chỉ-nhãn, c: option khóa-toàn-cụm `Go/yes`, d: Msg2Player, thêm Talk pages, overlay rỗng nguyên văn, callback giữ nguyên) và `listen::tests::tangmen_guard_dialog_is_vietnamese_over_protocol_and_keeps_callbacks` (giao thức thật: `talk` NPC Đường Môn Ba Lăng → `dlg_text Đường Môn thị vệ: Bản môn hùng cứ Tứ Xuyên…`, `choose` tới `dlg_opt 0 Gia nhập`/`dlg_opt 1 Không gia nhập` không lộ callback, chọn Gia nhập chạy đúng callback `yes` → `Căn cơ ngươi kém thế… <color=Red>Thập cấp<color>`, không còn chữ Hán `唐门侍卫`). Một khẳng định cũ sửa theo bản dịch seed có thật: `tangmen_script_blocks_under_lv10…` từ `contains("十级")` sang `contains("Thập cấp")` (khóa có trong overlay mặc định).
- **Giới hạn còn lại**: dòng chưa seed vẫn chữ Hán; `Say(<số>)` vẫn số thô; tên NPC trong thông báo combat đã được phủ ở M-vi-npcnames (`NpcNames`); overlay nạp theo cơ chế prefix-substring (khóa ngắn có thể xuất hiện trong câu khác — seed hiện toàn câu dài nên chưa gặp). **Cập nhật M-vi-itemnames (trạng thái hiện tại):** tên hiển thị vật phẩm cũng đã phủ 827/827 template bằng `data/vi/item_names.tsv` (783 mục, 0 Hán); định danh item nội bộ/script vẫn giữ Hán có chủ ý.

## M2.5-saynum — `Say(<id số>)` của Station.lua ra chữ Việt thật

- **Tập id**: grep lại `data/server/script` — chỉ `Global/Station.lua` có `Say(<số>)`, đúng 8 id 13962–13969 (dòng 30/32/56/58/84/113/115/135). Không id nào ngoài khoảng này.
- **File bảng**: `data/vi/string_ids.tsv` (UTF-8, `id<TAB>text`, dòng `#` là chú thích, giữ nguyên khoảng trắng cuối câu đúng như server1). Đường dẫn: env `JX_VI_STRING_IDS` nếu đặt, ngược lại `<data_root>/../vi/string_ids.tsv` (cùng quy ước overlay). `data/vi/overlay.tsv` không đổi.
- **Nguồn & bảng giải mã**: chuỗi TCVN3 trích inline từ `server clone/server1/script/global/station.lua` (chỉ đọc), giải bằng bảng `T3` của `scripts/parity/scan.py` (khớp 1-1 với `TCVN3_TABLE` trong `vi_overlay.rs`; byte lạ sẽ hiện `?`, không có byte nào lạ trong 8 câu). Đối chiếu theo hàm + nhánh rẽ, không theo thứ tự số:

| id | Station.lua repo (hàm / nhánh) | station.lua server1 (dòng) | Câu tiếng Việt |
|---|---|---|---|
| 13962 | `WayPointFun`, `i == 1` (chưa có điểm dừng) | 107 | `Xin lỗi!  Ta chỉ có thể đưa ngươi đến những nơi đã đi qua nhưng ngươi chưa đi đâu cả! ` |
| 13963 | `WayPointFun`, else (có danh sách) | 109 | `Xin lựa chọn: ` |
| 13964 | `WharfFun`, `nValidCount == 1` | 132 | `Xin lỗi!  Ngươi chưa đi đâu cả! ` |
| 13965 | `WharfFun`, else | 134 | `Khách quan muốn đi đâu?` |
| 13966 | `SelWharf`, `PrePay` thất bại (thiếu tiền thuyền) | 162 | `Không tiền không thể ngồi thuyền` |
| 13967 | `StationFun`, `nValidCount == 1` | 190 | `Xin lỗi!  Ta chỉ có thể đưa ngươi đến những nơi đã đi qua nhưng ngươi chưa đi đâu cả! ` |
| 13968 | `StationFun`, else | 192 | `Xin lựa chọn: ` |
| 13969 | `SelStation`, `PrePay` thất bại (thiếu tiền xe) | 219 | `Không tiền không thể ngồi xe! ` |

- **Plumbing**: `StringIds` (`vi_overlay.rs`, HashMap id→text; parse bỏ comment/trống, id không phải số nguyên bị bỏ dòng, thiếu file → rỗng) nằm ở `PlayerTables.string_ids: Arc<StringIds>` cạnh `vi` (`player.rs`), `BootReport.string_ids` + log mới `vi string ids N entries` (log cũ giữ nguyên). `cb_say` (`lua_vm.rs`, hàm `say_id_text`) nhận đối số đầu kiểu số Lua (int hoặc float nguyên, `fract()==0`); tra bảng **trước** `read_str` vì `lua_tolstring` đổi số thành chuỗi tại chỗ. Có id → dùng text làm nội dung Say rồi vẫn qua `vi.translate` như văn bản thường; số không nguyên, id không có trong bảng, hoặc thiếu file → giữ số thô như cũ. Say chuỗi, số option và callback không đổi.
- **Bảng StringResource của client không dùng**: `data/client/settings/StringResource.txt` lệch ngữ cảnh (13962 = "玩家：多谢神医指点！", 13966 = chủ tiệm tạp hoá, 13969 = xa phu ngoài thôn; chỉ 13968/13970 đúng), và `server1/settings/stringresource.txt` cũng lệch — nên lấy câu từ vị trí gọi trong station.lua server1.
- **Test**: `lua_vm::tests::say_numeric_id_uses_string_ids_else_keeps_raw_number` (id có → chữ, id thiếu → `99`, float `8.0` → chữ + option giữ callback, `7.5` và chuỗi `"7"` giữ nguyên, qua overlay, bảng rỗng → số thô); `lua_vm::tests::baling_driver_station_menu_prices_and_pays_through_the_real_script` (13969 → `Không tiền không thể ngồi xe! `) và `…waypoint_menu_is_free…` (13962); `listen::tests::baling_driver_without_money_or_landing_neither_charges_nor_moves_over_protocol` (giao thức thật: không còn `dlg_text 13969`, `dlg_text` khớp dòng 13969 của `string_ids.tsv`); `vi_overlay::tests::string_ids_parse_*` và `real_string_ids_cover_station_say_ids` (8 mục, không còn chữ Hán, 13968==13963); `boots_the_gameserver_tree` kiểm `string_ids.len()==8`.

## M2.5-client — tên tiếng Việt cho bản đồ tier 1 trên minimap/title

- **Nguyên nhân**: `display_map_name` (`bins/client/src/minimap.rs`) chỉ có danh sách viết cứng 8 tên Hán→Việt, nên các map tier 1 khác đều rơi về fallback nguyên chữ Hán từ tên thư mục (`唐门`, `武陵山`, `白水洞迷宫`, `伏流洞迷宫`).
- **Đường dẫn đối chiếu**: `data/client/settings/MapList.ini` (GBK, khớp `data/server/settings/MapList.ini` và cấu trúc `data/client/maps/...`), `map_dir` (`bins/client/src/world.rs:53`) lấy `file_name` của thư mục:
  - world 53 `两湖区\巴陵县` → file `巴陵县` → `Ba Lăng Huyện` (đã có, giữ nguyên).
  - world 25 `西南北区\唐门\唐门` → file `唐门` → thêm `Đường Môn`.
  - world 70 `两湖区\武陵山\武陵山` → file `武陵山` → thêm `Vũ Lăng Sơn`.
  - world 71 `两湖区\武陵山\白水洞迷宫` → file `白水洞迷宫` → thêm `Bạch Thủy Động Mê Cung`.
  - world 73 `两湖区\武陵山\伏流洞迷宫` → file `伏流洞迷宫` → thêm `Phục Lưu Động Mê Cung`.
- **Không nối `ui_state.map_name`**: đã kiểm tra cả hai nơi gán (`main.rs:1778`, `main.rs:2754`) — cả hai gán `d.file_name()` thô (tên Hán), không phải tên Việt, và không có nơi nào đọc trường này trong client (`hud_ui.rs:324` chỉ khai báo). Vì vậy sửa tối thiểu là bổ sung 4 mục vào `display_map_name`, không đổi `main.rs`/`hud_ui.rs`.
- **Test**: thêm unit test `minimap::tests::display_map_name_covers_loaded_tier1_maps` kiểm đủ 5 map tier 1 (53, 25, 70, 71, 73) với đường dẫn thư mục thật theo MapList, khẳng định chuỗi trả về đúng tên Việt và không chứa ký tự Hán (U+4E00..U+9FFF). `cargo test -p client`: 83/83 pass. Gate `~/harness/gates/verify.sh .`: PASS (cargo test toàn workspace).
- **Ảnh** (local, `out/` đã gitignore, không commit): `out/shots/m2-tangmen-mapname.png` — 800x600, nhân vật `TestHero` đứng ở Đường Môn (world 25, tọa độ `127424, 167520` = 3982, 5235 × 32), minimap/title hiện `Đường Môn` dưới tọa độ `1274, 1675`, không còn `唐门`.
  - Cách đặt nhân vật: sao lưu DB thật sang file tạm (`JX_DB_PATH=<tạm>/server.sqlite`), sửa trực tiếp trong DB tạm `characters.world=25, x=127424, y=167520` cho `TestHero` (không đụng `data/server.sqlite`), không dùng warp giao thức.
  - Ghi chú chụp: màn hình máy đang khóa nên `JX_SHOT` mặc định (surface cửa sổ) ra ảnh đen; đã dùng hook local tạm thời trong `main.rs` (camera `RenderTarget::Image` offscreen + `IsDefaultUiCamera`, env `JX_OFFSCREEN=800x600`) để lấy đúng frame render của client thật, sau đó khôi phục `main.rs` (không nằm trong commit).

## M2.4 — Đường Môn học đủ chiêu tới lv20

### Cơ chế học chiêu (không sửa Rust ở tầng engine)

- Script `data/server/script/两湖区/巴陵县/npc/巴陵县_唐门弟子对话.lua` (NPC 唐门侍卫 Ba Lăng; chính script mà test `tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10` chạy) trước đây chỉ `AddMagic(45)` trong `go()`.
- Engine đã đủ biểu đạt: `AddMagic(<id số>)` → `cb_add_magic` (`lua_vm.rs`) gọi `stats.learn_magic(id, level)` với level mặc định 0 (đặt `skills_changed` để `emit_script_outcome` gửi lại danh sách chiêu); `HaveMagic(id)` trả `-1` nếu chưa có, ngược lại là cấp hiện tại (0 = đã học nhưng chưa cộng điểm). Dùng `HaveMagic(id) == -1` làm cơ chế chống học trùng; `learn_magic` cũng không nhân bản dòng (giữ `max` cấp) nên gọi lại không làm mất cấp đã cộng.
- Sửa script: thêm hàm `LearnTangmenSkills()` (bảng `{id, cấp yêu cầu, tên}`): học chiêu nào chưa có mà `GetLevel()` đạt mốc, mỗi chiêu mới một `Msg2Player`. Được gọi ở (1) `go()` thay `AddMagic(45)` và dòng `Msg2Player` “霹雳弹” cứng (nay thông báo theo từng chiêu); (2) nhánh `GetFaction() == "唐门"` của `main()` nên đệ tử đã vào phái chỉ cần nói chuyện lại với 唐门侍卫 khi đủ cấp (kể cả nhân vật cũ chỉ có chiêu 45 sẽ được bù 43/44/46). Hành vi chặn dưới lv10, điều kiện Mộc hệ, nhãn nội bộ `"唐门"`, `SetTask/SetFaction/SetCamp/SetRank/NewWorld` giữ nguyên.

### Danh sách chiêu theo mốc (chốt theo `data/server/settings/Skills.txt` của repo)

| Mốc | Id | Tên | SkillStyle / LRSkill | Loại |
|---|---|---|---|---|
| lv10 | 43 | 唐门暗器 | 3 / 3 | bị động (không target, AttackRadius 0, DoHurt 0) |
| lv10 | 44 | 唐门刀法 | 3 / 3 | bị động |
| lv10 | 45 | 霹雳弹 | 0 / 0, TargetEnemy 1, bán kính 400 | chủ động (tấn công) |
| lv10 | 46 | 刀刃机关 | 4 / 2, bán kính 180 | chủ động kiểu bẫy (đặt xuống đất, `LvlSetScript` 夹子) |
| lv20 | 47 | 夺魂镖 | 0 / 0, TargetEnemy 1, bán kính 450, EqtLimit 100, HorseLimit 1 | chủ động (tấn công; bản gốc yêu cầu vũ khí phi tiêu) |
| lv20 | 48 | 心眼 | 3 / 3 | bị động |

Chiêu học ở cấp 0 và phải cộng điểm kỹ năng (`addskill <id>` → `add_skill`: cần `skill_points ≥ 1`, `level ≥ ReqLevel`, cấp chiêu kế tiếp ≤ `level - ReqLevel + 1` và ≤ `MaxLevel`) mới dùng được; `attack <npc> <skill>` đòi `have_magic(skill) ≥ 1`, nếu không trả `fail skill_not_learned`.

### Sửa file GB18030

- Script là GB18030 + CRLF, không phải UTF-8. Không dùng editor: file được decode `gb18030` → sửa chuỗi (kèm `\r\n`, mỗi chuỗi thay thế khẳng định chỉ khớp đúng 1 chỗ) → encode lại `gb18030` → ghi bytes. Trước khi ghi: kiểm `bytes_gốc.decode('gb18030').encode('gb18030') == bytes_gốc` (round-trip nguyên vẹn, nên mọi byte không đụng tới giữ nguyên) và sau khi ghi `decode(encode(x)) == x`. File cuối: không hợp lệ UTF-8 (đúng là GB18030), 3425 byte, không có LF trần. `git diff` chỉ hiện đúng các dòng mong muốn (3 vùng).

### Test

- `lua_vm::tests::tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10` (giữ nguyên các khẳng định cũ, thêm): lv10 nhập phái → có {43,44,45,46}, chưa có {47,48}; nói chuyện lặp ở lv10/lv15 → không đổi kỹ năng, không trùng; lv20 nói lại → thêm đúng {47,48} (2 thông báo), giữ cấp 45 đã cộng, nói tiếp lần nữa không có gì mới; nhập thẳng ở lv20 (`go`) → đủ 6 chiêu; người đã thuộc phái khác (少林派) lv30 không được chiêu 唐门.
- `listen::tests::tangmen_disciple_learns_all_skills_over_protocol_and_can_attack_with_them` (giao thức thật `talk`/`choose`/`addskill`/`attack`, World mẫu, NPC thật 唐门侍卫 + mục tiêu hostile hp lớn): chưa học → `attack ... 47` = `fail skill_not_learned`; nhập phái lv10 qua 5 bước hội thoại → đủ {43,44,45,46}, `faction=唐门`; lv19 chưa có 47; lv20 nói lại → phản hồi chứa `skills_end` (client nhận danh sách), đủ 6 chiêu, mỗi chiêu 1 bản, nói lặp không đổi; `addskill` từng chiêu → mỗi chiêu cấp 1; `attack` bằng cả 6 chiêu không trả `skill_not_learned`, và chiêu chủ động 45, 47 trả `ok attack 9101`. Đã kiểm: khôi phục script gốc thì cả hai test fail.
- Giới hạn: đường `attack` của server hiện KHÔNG phân biệt chiêu bị động/bẫy — mọi chiêu đã học (trừ 210) đều đánh được và gây `base_dmg + cấp*8` với 4 mana. Nên 43/44/46/48 “đánh được” chỉ theo nghĩa server không từ chối; chiêu thật sự tấn công là 45 và 47 (kiểm bằng `ok attack`). Chưa sửa (ngoài phạm vi: cần phân loại SkillStyle/hệ chiêu ở bước combat), không có kiểm tra `EqtLimit`/`HorseLimit` của 47. Cấu hình `Skills.txt` của chiêu 43–48 và công thức cấp (`script/skill/tangmeng`) không đổi.

## M2.2-exit — nạp world 11 (成都 / Thành Đô) cho trap `唐门to成都.lua`

- Vấn đề: trap cửa ra Đường Môn `西南北区/唐门/唐门/Trap/唐门to成都.lua` gọi `NewWorld(11, 3224, 5433)`, nhưng world 11 không có trong `WorldSet.ini` và không có dữ liệu map nên không warp (nhân vật đứng lại).
- Đường dẫn world 11 (kiểm bằng `MapList.ini` server và client của repo: `11=西南北区\成都\成都`; **không** ở `两湖区` như planner phỏng đoán). `.wor` có trong cả hai pak: `\maps\西南北区\成都\成都.wor`.
- `data/server/maps/WorldSet.ini`: thêm `World46=11`, `Count=47` (slot 46). `MapList.ini` (server/client) đã có sẵn `11=`, giữ nguyên. Phạm vi chỉ dữ liệu bản đồ world 11; không port script NPC/hệ thống Thành Đô (T2). Các map phụ của Thành Đô (vd. 成都信相寺后院地道迷宫, đã có sẵn minimap jpg trong repo) không nạp.

### Kê khai nguồn (chỉ đọc; trích bằng tool nhỏ dựa trên `jx-pak` của repo, quét toàn bộ lưới rect `.wor`, tên đường dẫn GBK + `file_name_to_id`; tool được kiểm trước trên world 25: 845 Region_S giống hệt bản đã commit ở M2.1)

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server clone/server1/pak/maps.pak`, `rect=165,142,215,172` | `data/server/maps/西南北区/成都/成都.wor` | 1 | 294 B |
| Server Region_S | `server1/pak/maps.pak`, lưới rect 51×31 = 1581 ô, pak có 827 ô | `data/server/maps/西南北区/成都/成都/v_<y>/<x>_Region_S.dat` | 827 | 1.798.412 B |
| Client `.wor` | `Client_VLTK/data/maps.pak`, `rect=165,141,215,172` | `data/client/maps/西南北区/成都/成都.wor` | 1 | 305 B |
| Client Region_C | `Client_VLTK/data/maps.pak` (các pak theo `package.ini`), lưới rect 51×32 = 1632 ô, pak có 968 ô | `data/client/maps/西南北区/成都/成都/v_<y>/<x>_Region_C.dat` | 968 | 7.792.744 B |
| Client sprite địa hình/vật thể | pak của `Client_VLTK` (`pak-export ground`, 303 tên sprite đọc từ Region_C; 302 có trong pak, thiếu `\system\spr\RegionTileDefault.spr` như M2.1) | `data/client/游戏资源/...` | 67 file **mới** (11 đã có và giống hệt, 224 đã có nhưng nội dung khác → giữ bản repo, không ghi đè) | 13.281.163 B |
| **Tổng** | | | **1864 file** | **22.872.918 B (≈ 22,9 MB)** |

- Quét thêm viền ngoài rect (160,135..225,180) cho kết quả y hệt (827 server / 968 client), không có ô nằm ngoài rect. Thư mục đích trước đó chỉ có 2 ảnh minimap `成都24.jpg`, `成都信相寺后院地道迷宫24.jpg` (giữ nguyên); phía server chưa có gì.
- Dưới ngưỡng 2500 file; dung lượng lớn hơn M2.1 (15,4 MB) chủ yếu do 67 sprite mới (13,3 MB) cho cảnh thành phố. Nêu rõ để người duyệt cân nhắc.
- Điểm đến trap `(3224, 5433) × 32 = (103168, 173856)` nằm trong Region_S `(201, 169)` có trong dữ liệu, ô đi được.

### Boot / test

- Boot server (DB tạm `JX_DB_PATH`, cổng 0): `worlds 47 listed, 43 loaded`; `ok  world  11  slot 46  1581 regions  indoor=false  西南北区\成都\成都`; map nạp `world  11  827 cells  760 npcs`. Còn 4 world thiếu `.wor` như cũ (63, 64, 88, 89).
- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 47 slot, 43 loaded, thêm khẳng định world 11 `Loaded`.
- Test warp tầng lệnh giao thức, chạy script thật: `listen::tests::tangmen_to_chengdu_trap_warps_into_loaded_world_11_over_protocol` — nạp thật world 25 và 11 từ dữ liệu repo (`boot` + `load_map`), gắn script thật `唐门to成都.lua` vào đúng ô trap thật của world 25 (tìm bằng tid trong dữ liệu map), `move` vào ô → phản hồi chứa `warp 11 103168 173856`, role ở `(11, 103168, 173856)`; khẳng định `map11.cells == 827` và ô đích không bị chặn. Đã kiểm: bỏ `World46=11` khỏi `WorldSet.ini` thì test fail (không có slot world 11).

### Ảnh client

- `out/shots/m2-chengdu.png` (local, `out/` đã gitignore): nhân vật đứng ở Thành Đô tại điểm đến của trap (world 11, `103168,173856`), thấy terrain (đất, cây), minimap hiện toạ độ `1031, 1738` và nhãn `成都`. Nhãn vẫn là **chữ Hán** vì danh sách tên Việt của minimap chưa có Thành Đô; không mở rộng trong lát này. Nhãn `唐门` trên minimap là điểm trap về Đường Môn.
- Cách làm: server `JX_DB_PATH=<file tạm>` cổng 0; tạo tài khoản + nhân vật qua giao thức, rồi đặt trực tiếp trong DB tạm `characters.world=11, x=103168, y=173856` (không dùng warp giao thức); `JX_AUTOLOGIN` + `JX_SHOT`. Log client không có `missing sprite`. Màn hình máy khoá nên `JX_SHOT` mặc định ra ảnh đen; dùng lại hook offscreen tạm thời trong `bins/client/src/main.rs` (đã khôi phục, không commit).

### Sửa chữ mục M2.2 (theo verifier)

- Số dòng `Global/Station.lua`: thống nhất `:140` (dòng gọi `ReturnFromPortal()`; `TownPortalFun` định nghĩa ở :139) ở mọi chỗ nhắc trong mục M2.2 (trước đó có chỗ ghi :139).
- “NPC trạm không tồn tại ở Đường Môn (cửa ra là obj, không phải NPC)” → “obj 传送门 là vật thể trên bản đồ, không phải NPC” (ý giữ nguyên: chưa có cơ chế tương tác obj nên chưa kích hoạt được trong game).
- Ghi chú `fight_state`: thêm vào mục M2.2 đoạn nêu đúng việc `fight_state = 1` bị `sync_zone_fight_state` ghi đè ngay trong cùng lệnh (`listen.rs:1392` nhánh `move`/trap, `:1615` nhánh `talk`/`choose`) khi đích là safe zone; mức ảnh hưởng thấp, xử lý ở M4.2 nếu cần. (Câu “ghi đè ở lệnh sau” không có trong `BAO_CAO.md` hiện tại — chỉ thêm câu đúng, không có câu sai để thay.)

## M4.2 — hệ Station (xe, thuyền, waypoint, PrePay) nối vào Lua

### Kết quả kiểm kê (nguồn: `Global/Station.lua`, script xa phu/trạm trong repo, C++ gốc `original-jxonline-minhphung/server/LINUX/Engine/ScriptFuns.cpp` + `Core/KTaskFuns.cpp`/`KPlayer.cpp`)

Script repo thật sự gọi các hàm sau (đã cài hết trong `lua_vm.rs`, đăng ký cạnh `NewWorld`):

| Hàm | Ai gọi trong repo | Cách dùng giá trị |
|---|---|---|
| `AddStation(n)` | `StationFun` (vòng `1..15` mỗi lần mở danh sách), đầu file 2 xa phu (Ba Lăng/Giang Tân: 1,2,4,5,6), 32 trap cổng thành (`AddStation(10)` v.v.) | không dùng trả về; thêm cuối danh sách nếu chưa có |
| `AddTermini(n)` | 129 trap hầm/mê cung (`鸡冠洞2to伏牛山东2.lua`: `AddTermini(125)`) | không dùng trả về |
| `GetStationCount()` | `StationFun`, `SelStation` | `Num = min(Count, 6)` làm cận vòng `for` |
| `GetStation(i, CurStation)` | `StationFun`, `SelStation` | `0` ⇒ bỏ qua; khác 0 ⇒ thêm mục “tên[giá两]/SelStation” |
| `GetStationName(id)` | nhãn menu, `Msg2Player` | chuỗi nối |
| `GetPrice2Station(cur, to)` | nhãn menu, `SelStation` | số nối vào nhãn và đối số `PrePay` |
| `GetStationPos(id)` | `SelStation` (+ `GMScript.lua`) | 3 giá trị `world, x, y` → `NewWorld` |
| `GetWayPoint(n)` | `WayPointFun`, `SelWayPoint` | `~= 0` mới thêm mục; `SelWayPoint` dùng `nSel+1` |
| `GetWayPointName/Pos(id)`, `GetTerminiFState(id)` | `WayPointFun`, `SelWayPoint` | tên; `world,x,y`; `SetFightState(nFightState)` sau `NewWorld` |
| `GetWharfCount(cur)`, `GetWharf(cur,i)`, `GetWharfPrice(cur,to)`, `GetWharfName(id)`, `GetWharfPos(id)` | `WharfFun`, `SelWharf` (5 script thuyền phu) | như trạm xe |
| `PrePay(n)` | `SelStation`, `SelWharf` | `== 1` ⇒ đi, ngược lại `Say` “không đủ tiền” |
| `NewWorld`, `ReturnFromPortal`, `SetFightState`, `Msg2Player`, `Say` | đã có | `NewWorld` nay biết `PrePay` (xem dưới) |

Không cài (script repo không gọi): `GetPrice2WayPoint`, `GetAllStationCount`/`GetCity`. `SetLogoutRV`: duy nhất `missions/宋金战场pk战/宋金战场pk大战.lua:47` (`SetLogoutRV(0)`), C++ `LuaSetPlayerRevivalOptionWhenLogout` = `SetLoginType(0/1)` (kiểu hồi sinh khi đăng nhập lại); repo chưa có trạng thái login-type và script đó thuộc chiến trường Tống–Kim, không phải Station ⇒ không cài, để lát chiến trường.

### Quy tắc theo C++ gốc (đã bám sát)

- Giá = **đơn vị giá (ô góc ma trận, `10` cho Station/Wharf) × ô giá** (`g_StationPriceUnit`, `KCore.cpp:340`), hàng = đích, cột = đi. Cùng trạm hoặc id lạ = 0; ô `-1` trả `-đơn vị` (âm). Ví dụ Ba Lăng→Nam Nhạc `100`, Giang Tân→Thành Đô `100`, Ba Lăng→Thành Đô không có tuyến (âm).
- `GetStation(n, cur)` = trạm thứ n **đã ghi** (thứ tự thêm) loại trừ `cur` và chỉ lấy trạm có giá từ `cur` > 0 (`LuaGetPlayerStation`). `GetStationCount()` = số trạm đã ghi (gồm cả trạm hiện tại).
- `AddTermini` giữ tối đa 3 waypoint gần nhất (đầy thì bỏ cũ nhất, trùng thì bỏ qua, `LuaAddPlayerWayPoint`); `GetWayPoint(n>3)` = 0.
- `GetStationPos`/`GetWharfPos`: chọn ngẫu nhiên một trong `COUNT` điểm đầu; `COUNT<=0` (龙泉村, 大理府, 临安府, 龙门镇) **không trả giá trị** (script gọi `NewWorld(nil,nil,nil)`).
- Tên mặc định khi id lạ: `无名城` / `未知码头` / `未记录`.

### Lưu trữ “đã đến” (không đổi schema, vẫn schema v5)

- Dùng đúng task id của C++ gốc (`KTaskFuns.h`): **201–203** = 3 waypoint (mỗi ô một `WayPoint.ID`, cũ nhất trước); **210–217** = danh sách trạm, mỗi task hai trạm (16 bit thấp = đến trước, 16 bit cao = đến sau), tối đa 16 trạm (`Station.txt` chỉ có 15) để không chạm 220/221 (`TASKVALUE_TIMERTASK_*`). Kiểm bằng grep: script trong repo chỉ dùng task id số ≤ 63 và không có id biến ⇒ không trùng; lưu qua `tasks` JSON sẵn có (state_sig/`commit_change` đã bao `tasks`).
- Lệch nhỏ so với gốc: gốc khi nạp lại đọc cặp trạm theo thứ tự cao→thấp (làm đảo thứ tự từng cặp sau khi đăng nhập lại); bản này đọc thấp→cao nên thứ tự thêm được giữ nguyên qua relog. Id không có trong `Station.txt`/`WayPoint.txt` bị bỏ qua (gốc lưu rác).
- Truy cập bảng: `PlayerTables.travel: TravelTables` (nạp trong `PlayerTables::load`, thêm 1 trường; không đổi chữ ký `run_script*`/test cũ). Hai chữ ký có đổi: `run_script_with_items(..., func_name, sel: Option<i32>, player, items)` và `run_role_script(..., func, sel)` — `choose` của hội thoại `Say` nay **truyền chỉ số mục chọn (0-based) làm đối số** vào callback (trước đây không truyền nên `SelStation(nSel)`/`SelWharf(nSel)`/`SelWayPoint(nSel)` sẽ lỗi `nil + 1`). Callback của `Talk` vẫn không có đối số. Các callback cũ (`yes`, `go`, ...) không đọc đối số nên không đổi hành vi.

### Luồng PrePay (không tạo lỗ hổng tiền)

- `PrePay(n)`: `n <= 0` không trả giá trị (như gốc); đủ `stats.cash` thì trừ ngay và ghi vào “tiền ứng” của lần chạy script, trả 1; thiếu tiền trả 0, tiền không đổi. Mọi thay đổi `stats.cash` chỉ nằm trong `ScriptPlayerView` và chỉ được áp vào role rồi `commit_change` (cùng snap/rollback hiện có) nên lưu lỗi thì tiền, vị trí và danh sách trạm cùng rollback (test chèn lỗi lưu).
- `NewWorld` thành công ⇒ tiền ứng được giữ (tương đương `m_nPrePayMoney = 0` trong `KNpc.cpp:5559`). `NewWorld` thất bại (world chưa nạp, đối số nil/không phải số, ví dụ 龙泉村 không có điểm đến) hoặc script kết thúc mà không còn `NewWorld` thì **hoàn lại đúng số tiền ứng** (gốc hoàn qua `RecoverPlayerExchange` khi đổi server thất bại). Hai `PrePay` liên tiếp được cộng dồn (gốc ghi đè rồi mất tiền lần đầu). Kết quả: Station.lua theo luồng gốc, “thiếu tiền” = không trừ, không warp, `Say` đường dẫn gốc; “không có đích” = không mất tiền.
- Lưu ý hiển thị: `Say(13969, 0)`… trong `Station.lua` dùng id chuỗi (`StringResource.txt`) mà bảng chuỗi repo lệch (13969 = lời thoại khác), hội thoại vẫn hiện số `13969` như mọi `Say(<số>)` hiện tại; chưa nối `translate` (lát M2.5-wiring) — xem mục M2.5-wiring: đã điều tra, bảng client lệch id nên vẫn để số.

### Câu hỏi “trạm chưa đến / trạm world chưa nạp” (từ script, không tự quyết)

- `StationFun` của repo (và của server1: vòng `1..16`) **tự `AddStation` cả 15 trạm mỗi lần mở danh sách**, nên với xa phu thật mọi trạm có giá (> 0) từ trạm hiện tại đều hiện ra và trả tiền đi thẳng được, kể cả chưa từng đến. Quy tắc “chưa đến thì không liệt kê” chỉ còn ở cấp API (`GetStation` chỉ xét trạm đã ghi — test inline `station_api_lists_only_recorded_stations_with_a_priced_route`).
- Danh sách còn bị cắt ở 6 mục (`Num = min(Count, 6)` với `Count = 15`, vòng duyệt 6 lượt `GetStation(i)`).
- Đích thuộc world chưa nạp: `GetStation` vẫn liệt kê (không lọc theo world); chọn thì `NewWorld` trả 0, hiện “Bản đồ N chưa được tải…” và tiền ứng được hoàn.
- Bảng đã dựng từ dữ liệu thật (giá đã nhân 10; “nạp” = world có trong `WorldSet.ini` và có `.wor`):

| Xa phu (script repo) | Đi được (đích world đã nạp) | Hoàn tiền (world chưa nạp / không có điểm) |
|---|---|---|
| 巴陵县 (id 10, world 53) | 南岳镇 100 (world 54) | 龙泉村 300 (không có điểm) |
| 南岳镇 (11, world 54) | 巴陵县 100 | — |
| 江津村 (8, world 20) | 成都府 100 (11), 襄阳府 400 (78), 扬州府 500 (80) | 凤翔府 300 (1), 汴京府 400 (37) |
| 襄阳府 (5, world 78) | 成都府 300, 扬州府 100, 江津村 400 | 凤翔府 (1), 汴京府 (37), 稻香村 100 (101, world có slot nhưng 0 cells ⇒ hoàn tiền; đi được thật từ T2-4a), 朱仙镇 300 (100, như vậy), 永乐镇 (99) |
| 扬州府 (6, world 80) | 成都府 400, 襄阳府 100, 江津村 500 | 凤翔府, 汴京府, 稻香村 100 (0 cells ⇒ hoàn tiền; đi được thật từ T2-4a), 朱仙镇 400 (0 cells), 永乐镇 |

- **Phát hiện mâu thuẫn với kỳ vọng “Ba Lăng ↔ Thành Đô”**: `StationPrice.txt` không có tuyến xe giữa 巴陵县 (id 10) và 成都府 (id 2) (cả hai chiều là `-1`); Thành Đô chỉ nối với 凤翔/汴京/襄阳/扬州/江津村/稻香村/永乐/朱仙镇. Thành Đô cũng không có script xa phu trong repo (chỉ trap `连接Trap`). Nên test Thành Đô dùng xa phu 江津村 (`西南北区--江津村-驿站车夫对话.lua`, id 8 → 成都府 100); chiều từ Thành Đô đi các trạm khác chờ script xa phu Thành Đô (không có trong repo). Ba Lăng đi thuyền (`WharfFun`) tới 江津村/襄阳/扬州 (400/100/400).

### Đường 土地符 (TownPortal)

- `TownPortalFun` = `ReturnFromPortal()` giữ nguyên ngữ nghĩa M2.2-fix (dùng MỘT lần, xoá điểm, không tính tiền). Đường ghi điểm đã nối ở M2.6d (lệnh `use <uid>`, xem mục M2.6d cuối file); các test lúc đó đặt trực tiếp `return_pos` như M2.2-fix vẫn giữ nguyên. Đi xe trả tiền (`NewWorld`) không ghi điểm quay về (đã có khẳng định trong test).

### Test (đều đã thử phá để chắc chúng bắt lỗi)

- `travel_tables.rs`: `real_station_list_round_trips_in_tasks_210_to_217_and_rejects_unknown_ids`, `real_waypoint_list_is_a_three_slot_fifo_in_tasks_201_to_203`, `real_prices_multiply_the_corner_unit_and_mark_missing_routes_negative`, `real_landing_positions_use_only_the_counted_points`.
- `lua_vm.rs` (script thật): `station_api_lists_only_recorded_stations_with_a_priced_route`, `waypoint_api_keeps_the_three_latest_and_reads_table_rows`, `prepay_is_refunded_unless_a_warp_happens_and_rejects_non_positive`, `baling_driver_station_menu_prices_and_pays_through_the_real_script` (danh sách “南岳镇[100两]”, “龙泉村[300两]”, 15 trạm ghi theo đúng thứ tự, trừ 100, warp `54 1588 3098`, thiếu tiền, không có điểm đến, world chưa nạp), `jiangjin_driver_reaches_chengdu_for_100_and_lists_only_priced_routes`, `baling_ferry_lists_wharf_routes_and_charges_the_fare`, `baling_driver_waypoint_menu_is_free_and_sets_the_table_fight_state`, `town_portal_menu_uses_the_stored_point_once_without_charging`.
- `listen.rs` (giao thức `talk`/`choose`, map thật world 54/20/11 nạp từ dữ liệu repo): `baling_driver_trip_over_protocol_pays_once_records_stations_and_rolls_back_on_save_failure` (store chèn lỗi lưu ⇒ `fail save_failed`, tiền/vị trí không đổi; thử lại ⇒ `warp 54 50816 99136`, tiền 500→400 cả bộ nhớ lẫn DB, `tasks[210]` đúng, `return_pos` vẫn 0), `baling_driver_without_money_or_landing_neither_charges_nor_moves_over_protocol`, `jiangjin_driver_takes_the_player_to_chengdu_over_protocol` (cash 150→50, warp tới một trong hai điểm thật của Thành Đô), `town_portal_menu_returns_to_the_stored_point_once_and_never_again_over_protocol` (điểm dùng một lần, lần hai không đổi vị trí, tiền không đổi).
- Phá thử (rồi hoàn lại): bỏ trừ tiền trong `PrePay` ⇒ 7 test fail; bỏ hoàn tiền ⇒ test thiếu-điểm-đến và prepay fail; bỏ truyền `sel` ⇒ 3 test giao thức fail; đảo chiều giá ⇒ 2 test fail.
- Sửa kèm: `tangmen_to_chengdu_trap_warps_into_loaded_world_11_over_protocol` (M2.2-exit) là test **chập chờn sẵn có** (5/40 lần fail ở HEAD `1506556a` do lấy ô trap đầu tiên theo thứ tự `HashMap`, có ô trap nằm trên ô bị chặn ⇒ `fail blocked`). Chọn ô trap đi được theo thứ tự cố định; sau sửa 0/60 lần fail. Chỉ đổi đoạn chọn ô trong test, không đổi code chạy.

### Giới hạn còn lại

- Chưa có đường ghi `return_pos` (土地符/item-use), xa phu Thành Đô đã có ở M4.2b; các thành khác (凤翔/汴京/永乐/朱仙镇/稻香村) chưa có script và world chưa nạp.
- Giá `WayPointPrice` (`GetPrice2WayPoint`) chưa cài vì script repo không gọi; `WayPointFun` miễn phí đúng như script.
- `Say(<id chuỗi>)` còn hiện số (chưa nối translate); `SetLogoutRV` chưa cài (chiến trường Tống–Kim).
- `GetStationPos`/`GetWharfPos` chọn ngẫu nhiên giống gốc nên test chấp nhận tập điểm hợp lệ, không cố định.

## M4.2-fix — đóng cảnh báo verifier_strong

- Tràn chỉ số từ Lua trong callback trạm/bến/waypoint: `cb_get_station` (`lua_vm.rs:846-848`), `cb_get_way_point` (`:899-901`), `cb_get_wharf` (`:945-947`) đổi `nth - 1` sang `checked_sub(1)` rồi `usize::try_from(..).ok()`; `math.mininteger` rơi vào nhánh ngoài khoảng và trả `0` như trước, không panic. Test `station_waypoint_and_wharf_indices_treat_mininteger_as_out_of_range` (`lua_vm.rs:1823`): Lua truyền `math.mininteger` cho `GetStation`, `GetWayPoint`, `GetWharf`, khẳng định giá trị `-9223372036854775808` và cả ba trả `0`.
- Nhân giá chưa kiểm tràn: `station_price` (`travel_tables.rs:491`) và `wharf_price` (`:500`) đổi `unit * fare` sang `saturating_mul`. Test `prices_saturate_instead_of_overflowing_on_huge_unit_and_fare` (`travel_tables.rs:883`): bảng giả unit 1e9 × fare 100 trả `i32::MAX`, unit -2e9 × fare 100 trả `i32::MIN`, không panic.
- Relog trạm: thêm bước `logout` → `login trip pw` → `selectchar Trip` vào cuối test giao thức `baling_driver_trip_over_protocol_pays_once_records_stations_and_rolls_back_on_save_failure` (`listen.rs`), khẳng định trạm đích id 11 (南岳镇) vẫn có trong `visited_stations` cả trên role vừa nạp lại lẫn bản ghi DB sau khi đi công thành.

## M4.2b — xa phu Thành Đô (成都府 驿站车夫) đóng khứ hồi Đường Môn → Thành Đô → Giang Tân → Ba Lăng

### Cơ chế gán dialog (đã tra, không cần sửa `NpcS.txt`)

- Script hội thoại của NPC **không** lấy từ `NpcS.txt`: bảng đó không có cột script hội thoại (chỉ `ActionScript`/`LevelScript` của combat; template 238 = `车夫乙三`, `Kind` 3, hai cột này trống). Đường script nằm **trong từng NPC instance của file map**: `region.rs::npcs_in_region` đọc `KSPNpc` (`template`, `x`, `y`, tên, `kind`, chuỗi script) → `NpcSpawn.script` → `build_npcs` → `NpcInstance.script`; `talk <id>` chạy đúng chuỗi đó (`listen.rs`, nhánh `talk`).
- World 11 có 4 NPC `车夫` (template 238, kind 3) có sẵn trong dữ liệu map, cùng script `\script\西南北区\成都\成都\职能npc\西南北区-成都府--驿站车夫对话.lua`, toạ độ `(104395,160114) (96559,162841) (102326,166191) (96892,158668)`; script nằm cạnh `西南北区-成都府--驿站驿官对话.lua` (驿官, chưa port). Repo chưa có thư mục `职能npc` của Thành Đô, nên lát này chỉ cần **tạo file script đúng đường dẫn đó**. `NpcS.txt` giữ nguyên (không patch GB18030).
- Điểm đáp từ Giang Tân (`Station.txt` id 2 → `11, 3193×32, 5192×32`) cách xa phu `(102326,166191)` khoảng 157 đơn vị ⇒ người chơi vừa tới là nói chuyện được ngay (`talk` yêu cầu ≤ 400).

### Script port (UTF-8 + BOM, CRLF)

`data/server/script/西南北区/成都/成都/职能npc/西南北区-成都府--驿站车夫对话.lua`, nguồn `server1/script/西南北区/成都/成都/职能npc/西南北区-成都府--驿站车夫对话.lua` (276 byte: `CurStation = 2`, `Include(station.lua)`, `main` gọi `CityStationCommon(<câu chào>)`).

- **Không tái dùng nguyên script xa phu Giang Tân/Ba Lăng của repo**: hai script đó có `AddStation(...)` riêng, kiểm cấp `GetLevel() >= 10`, menu “前往五大門派” (`NewWorld` cứng) và lời thoại Trung; server1 Thành Đô khác hẳn (không có các thứ đó). Mẫu dùng chung giữa các xa phu repo là `CurStation = <id trạm>` + `Include Station.lua` + menu gọi `WayPointFun`/`StationFun`/`TownPortalFun`; script mới theo đúng mẫu đó với `CurStation = 2`.
- **Phần cắt**: bản server1 gọi `CityStationCommon` trong `Global/Station.lua` của server1 (hàm không có trong `Global/Station.lua` của repo, kéo theo `DailogClass`, `G_ACTIVITY:OnMessage("ClickNpc")`, `GetLastDiagNpc`, `NpcName2Replace` và hàng Include sự kiện/chiến trường). Đã cắt: toàn bộ hook sự kiện (`G_ACTIVITY`), các mục menu của `CITY_OPTIONS` ngoài 3 mục lõi — Hoa Sơn cảnh kỹ trường (`go_HSBattle`), chiến trường công thành/huấn luyện (`GoCityWar`/`GoDemoWar`, điều kiện `WhichWarBegin`/`GetGlbValue(2)`), đảo Tẩy Tuỷ (`GotoClearSkillMap`), nhiệm vụ Dã Tẩu (`tl_moveToTaskMap`, `GetTask(1021)`), Tín Sứ (`messenger_wagoner`, `GetTask(1204)`), Chiến Long Động (`OnGoToNewLiangShuiDong`) — cùng `SetProtectTime`/`AddSkillState(963)`/xử lý tired-time của bản `SelStation` server1 (repo dùng `Station.lua` gốc). Giữ: `CurStation = 2`, `Include("\\Script\\Global\\station.lua")`, 3 mục lõi `WayPointFun`/`StationFun`/`TownPortalFun` và nhánh huỷ.
- Chữ: server1 lưu tiếng Việt TCVN3 (đọc bằng GB18030 ra chữ rác); câu chào và nhãn menu được giải mã bằng bảng TCVN3 của `vi_overlay.rs` (Thật chán quá, đợi cả ngày rồi cũng không có ai đi xe, tên nhóc kia muốn đi đâu? / Những nơi đã đi qua / Những thành thị đã đi qua / Trở lại địa điểm cũ) rồi ghi UTF-8. Câu huỷ lấy từ `StationOnCancel` của server1 (Có tiền thì hãy quay lại nhé!) đặt thành `OnCancel` (nhãn “Không cần đâu”). Không kiểm cấp 10 (server1 Thành Đô không kiểm).

### Tuyến từ Thành Đô (id 2) — đọc từ `Station.txt`/`StationPrice.txt` (ô = hàng đích, cột đi; × 10)

`GetStation` lọc trạm có giá > 0 và `StationFun` chỉ lấy 6 mục đầu (`Num = min(Count, 6)`, giới hạn sẵn có của `Station.lua`), nên menu thật là: 凤翔府 200, 汴京府 300, 襄阳府 300, 扬州府 400, **江津村 100**, 稻香村 500 (永乐镇 300, 朱仙镇 400 có giá nhưng bị cắt khỏi 6 mục đầu). Ba Lăng↔Thành Đô vẫn là `-1`; đường về Ba Lăng = Thành Đô → 江津村 (100, `Station.txt` id 8 → world 20 `(3450,6106)×32`) rồi thuyền 江津村 → 巴陵县 (`WharfPrice`: hàng 巴陵县, cột 江津村 = 40 ⇒ **400**, `CurWharf = 2`, cần cấp ≥ 10; điểm đáp `Wharf.txt` id 5: world 53 `(1519,2894)` hoặc `(1803,3148)` ×32). Đích 凤翔/汴京 (world 1, 37) chưa nạp ⇒ chọn thì hoàn tiền như M4.2; 襄阳/扬州 đã nạp; 稻香村 (world 101) chỉ có slot, 0 cells nên cũng hoàn tiền cho tới T2-4a.

### Test giao thức (server thật qua TCP, không `JX_DEV`, NPC thật nạp từ map) — `bins/gameserver/tests/protocol_persistence.rs`

- `chengdu_driver_pays_100_to_jiangjin_then_ferry_reaches_baling_over_real_npcs`: nhân vật đặt (qua DB, cách `baling_smith_sale…` làm) tại điểm đáp Thành Đô, cấp 10, 1000 lượng → `npcs` tìm `车夫` thật → `talk` → menu 3 mục → `choose` StationFun → danh sách đúng 6 mục như trên, không có giá âm → chọn `江津村[100两]` → `warp 20 110400 195392`, tiền 1000→900 (cả `stats` lẫn SQLite, world 20) → `logout`/`login`, đặt vị trí cạnh `船夫` thật của Giang Tân `(107537,201049)` (đi bộ từ bến xe tới bến thuyền chưa phải việc của lát này) → `talk` → `坐船` → `巴陵县[400两]` → `warp 53 …` một trong hai điểm bến, tiền 900→500 (stats + SQLite, world 53).
- `chengdu_driver_without_100_cash_neither_charges_nor_warps`: 99 lượng, chọn `江津村[100两]` ⇒ không `warp`, tiền 99, SQLite vẫn world 11 đúng toạ độ cũ.
- Phá thử (rồi hoàn lại): bỏ file script ⇒ cả hai fail; đổi `CurStation = 2` thành `3` ⇒ cả hai fail.

### Giới hạn

- `Say(<id>)` của `Station.lua` (13968/13969…) vẫn hiện số (xem M4.2). Danh sách trạm bị cắt ở 6 mục. 驿站驿官 (`西南北区-成都府--驿站驿官对话.lua`) và các NPC khác của Thành Đô chưa port.
- Chuyến Đường Môn → Thành Đô đã có test `tangmen_to_chengdu_trap_warps_into_loaded_world_11_over_protocol` (listen.rs); lát này nối tiếp từ điểm đáp Thành Đô, hai đoạn chưa chạy liền một test.

## M2.6a — damage/mana chiêu chủ động theo công thức `GetSkillLevelData`

### Ánh xạ skill → file công thức (đọc từ `Skills.txt`, không suy đoán)

Mỗi dòng `Skills.txt` có `LvlSetScript` (đường file) + `LvlSetting1..10` (tên trường truyền vào làm tham số đầu của `GetSkillLevelData(levelname, data, level)`). Hàm trả chuỗi `"p1,p2,p3"`. Đầu vào `level` = cấp chiêu đã cộng điểm (`have_magic`, tức `PlayerSkill.level`; chiêu 0 điểm vẫn `fail skill_not_learned`).

| Skill | Style | File | Trường dùng | Công thức (cấp lv) | Dùng ở đường attack? |
|---|---|---|---|---|---|
| 45 霹雳弹 | 0 | `tangmeng/霹雳弹.lua` | `firedamage_v` (p1=min, p3=max), `skill_cost_v` (p1) | min=10+10·lv, max=48+27·lv, mana=12 | CÓ: damage = roll(min..max) của script (KHÔNG cộng base); mana=12 |
| 47 夺魂镖 | 0 | `tangmeng/夺魂箭.lua` | `physicsenhance_p` (p1=%), `skill_cost_v`, `poisondamage_v` | enhance=50+25·lv %, mana=16 | CÓ: damage = roll(base_min·(100+enhance)/100 .. base_max·(100+enhance)/100); mana=16. `poisondamage_v` chưa dùng (chưa có DoT) |
| 50 追心箭 | 0 | `tangmeng/双向箭.lua` | `physicsenhance_p`, `skill_cost_v`, `poisondamage_v` | enhance=20·lv−35 %, mana=20 | CÓ (cùng cơ chế 47); poison chưa dùng |
| 54 漫天花雨 | 0 | `tangmeng/漫天花雨.lua` | `physicsdamage_v`, `skill_cost_v`, `poisondamage_v` | min=38+12·lv, max=241+47·lv, mana=40 | CÓ; poison chưa dùng |
| 58 天罗地网 | 0 | `tangmeng/天罗地网.lua` | `physicsenhance_p`, `skill_cost_v` | enhance=90+15·lv %, mana=100 | CÓ |
| 249 小李飞刀 | 0 | `tangmeng/小李飞刀.lua` | `physicsdamage_v`, `skill_cost_v` | min=388+22·lv, max=748+41·lv, mana=80 | CÓ |
| 250 小李飞刀子 | 0 | `tangmeng/小李飞刀.lua` | chỉ `skill_cost_v` | — | KHÔNG (không có trường damage ⇒ giữ công thức tạm) |
| 46 刀刃机关 | 4 (bẫy) | `tangmeng/夹子.lua` | `physicsdamage_v`, `summonnpctime_v`, `skill_cost_v` | — | KHÔNG (bẫy: giữ nguyên theo yêu cầu) |
| 43 唐门暗器, 44 唐门刀法, 48 心眼, 51 青木功, 253 驭毒蚀骨 | 3 (bị động) | `暗器/刀法/心眼/青木功/yudu-shigu.lua` | `*_p`, `attackspeed_v`, `lightingres_p` | — | KHÔNG (bị động, giữ nguyên). 青木功 dùng `log10` (shim mới) |
| 55 淬毒术, 57 冰魄寒光 | 2 (buff) | `毒附加.lua`, `冰附加.lua` | `addpoisondamage_v`/`addcolddamage_v`, `skill_cost_v` | — | KHÔNG (buff tự thân) |
| 187, 194, 227, 228 | 0 | lấy chung `漫天花雨.lua`/`小李飞刀.lua` | — | — | KHÔNG (xem “Fallback” bên dưới) |

Tiêu chí áp dụng (trong `player.rs::load_skill_formulas`): `SkillStyle = 0` + có `LvlSetScript` + ít nhất một trường trong {`physicsdamage_v`, `firedamage_v`, `colddamage_v`, `lightingdamage_v`, `physicsenhance_p`}. Cơ chế này chạy cho mọi môn phái có công thức (không chỉ Đường Môn); đường đánh thường (1/2/53) không đổi.

Ý nghĩa trường: `_v` damage = (min, ?, max) với p2 không dùng cho damage tức thời; `skill_cost_v` p1 = mana; `physicsenhance_p` p1 = % cộng vào sát thương vật lý cơ bản. Thành phần cộng thêm của nhân vật (sức mạnh, trang bị…) vẫn nằm trong `base_dmg` như cũ.

### Cơ chế thực thi: tiền tính lúc boot

Chọn tiền tính (không on-demand): `PlayerTables::load` chạy từng script công thức một lần bằng `lua_vm::eval_skill_level_script` (LuaState mới, gọi đúng `GetSkillLevelData(name, 0, lv)` cho lv = 1..MaxLevel), lưu bảng skill×cấp (`SkillLevelEffect`: cost, dmg_min, dmg_max, `phys_enhance_pct: Option<i32>` — `Some` chỉ khi skill có nhánh `physicsenhance_p`) trong `PlayerTables.skill_formulas`. Lý do: handler attack giữ khoá `accounts` + `npcs` nên không nên dựng LuaState trong đòn đánh; kết quả vẫn lấy nguyên từ script gốc; tra bảng O(1), không có đường lỗi runtime trong combat. Chi phí boot đo được ~ms (toàn bộ `lua_vm` test 0.10s).

`log10` thêm vào `LUA4_PRELUDE` (`log10 = function(x) local r = math.log(x,10); return math.tointeger(r) or r end`): log10(1000)=3, log10(2)≈0.30103, số nguyên cho kết quả nguyên như Lua4.

Damage (`combat.rs::skill_formula_damage`, sửa ở M2.6a-fix) theo nhóm trường, đối chiếu C++ gốc (`original-jxonline-minhphung/shared/Core/Src`):

- (a) Có `physicsenhance_p` (47, 50, 58): base vật lý của nhân vật chỉ vào tổng ở nhóm này. Biên `[min,max]` vật lý được scale TRƯỚC (`min·(100+p)/100`, `max·(100+p)/100`), rồi roll một lần trong `[scaled_min, scaled_max]`. Gốc: `KNpc::AppendSkillEffect` (KNpc.cpp:2493-2497) ghi `nMinDamage·(100+p)/100`/`nMaxDamage·(100+p)/100` vào packet; `KNpc::ReceiveDamage` (KNpc.cpp:2400) → `CalcDamage` (KNpc.cpp:2125-2139) roll `nMin + g_Random(nMax-nMin)` trên biên đã scale; `KPlayer::GetEchoDamage` (KPlayer.cpp:6058+) cộng cùng công thức cho bảng hiển thị.
- (b) Chỉ có `physicsdamage_v`/`firedamage_v`/`colddamage_v`/`lightingdamage_v` (45, 54, 249): packet lấy thẳng `nValue[0]`/`nValue[2]` của script (KNpc.cpp:2517-2521 cho `physicsdamage_v`, 2540-2546 cho `firedamage_v`) và roll trong biên đó; KHÔNG cộng base vật lý và KHÔNG scale bởi enhance (`nMinDamage` chỉ được đọc trong nhánh `physicsenhance_p`; slot vật lý của packet trống nếu skill không có enhance, `if (nMin + nMax <= 0) return` ở CalcDamage). Ví dụ 45 lv1 = roll 20..75 (trước fix là `base+20..base+75`).
- (c) Có cả hai: `physicsdamage_v` và `physicsenhance_p` dùng CHUNG slot 2 của `m_DamageAttribs` (KSkills.cpp:2442-2447), cái nạp sau ghi đè cái trước; code mô phỏng đúng thứ tự `LvlSetting`. Dữ liệu thật: không skill nào trong bảng tiền tính có cả hai (47/50/58 chỉ enhance; 45/54/249 chỉ `_v`). Phần nguyên tố (fire/cold/lighting) là packet riêng, cộng thêm; engine này cộng gộp các biên `_v` rồi roll một lần (gốc roll từng packet riêng). Có skill thật đang bị roll gộp một lần như vậy: vật lý+hỏa (117/119/122/125/128), vật lý+băng (80/85/91/241/243), lôi+vật lý (169/176/179/237); chưa ở tier 1 Đường Môn (45/47/50/54/58/249 không dính), nên chưa ảnh hưởng người chơi Đường Môn hiện tại nhưng là lệch so với gốc.
- Không dựng lại: cộng `m_CurrentMeleeEnhance/RangeEnhance/HandEnhance` theo loại vũ khí (KNpc.cpp:2498-2514) và `m_CurrentAddPhysicsDamage` — engine chưa có các trường này.

Roll dùng `damage_roll` (seed `^0x5C11`; từ M2.6a-fix2 là nửa mở `[lo,hi)`, xem mục M2.6a-fix2); mana trừ `cost` công thức (mặc định 4 nếu công thức không có cost). Nhánh thiếu mana giữ `fail no_mana` như cũ. Chiêu không có công thức: `base + lv·8`, mana 4 (không đổi).

### M2.6a-fix2 — base vật lý theo vũ khí + `damage_roll` nửa mở

Đối chiếu C++ gốc (`original-jxonline-minhphung/shared/Core/Src`):

- `KPlayer::SetNpcPhysicsDamage` (KPlayer.cpp:1975-2003) + `KItemList::GetWeaponDamage` (KItemList.cpp:83-129): không vũ khí ⇒ min=max=`str/5+1`; vũ khí cận chiến (`equip_meleeweapon`) ⇒ `weapon + str/5` (KHÔNG +1); vũ khí tầm xa (`equip_rangeweapon`) ⇒ `weapon + dex/5` (không dùng str). `STRENGTH_SET_DAMAGE_VALUE = DEXTERITY_SET_DAMAGE_VALUE = 5` (KPlayer.h:27-28).
- Code (`player.rs::damage_min/damage_max`, helper `stat_damage_term`): phân loại bằng `equipped[2].detail` (ô vũ khí, `detail` 0 = cận chiến, 1 = tầm xa — cùng quy ước `equip_slots_for_detail`/`ItemCatalog::load` sẵn có, không thêm phân loại mới). Công thức: `stat_term + (base·(100+dmg_pct)+50)/100 + flat_dmg`, `stat_term` = `eff_str/5` (cận chiến) | `eff_dex/5` (tầm xa) | `eff_str/5+1` (không vũ khí). Nhánh không trang bị khớp C++ nên số không đổi (5/5 với str 20). Lệch trước đó: có vũ khí cận chiến bị thừa +1; tầm xa dùng nhầm str thay vì dex.
- Số tay (nhân vật Mộc str 20, dex 35, catalog thật): 铁匕首 (cận chiến 4..7) ⇒ 8/11 (cũ 9/12); 金钱镖 (tầm xa 4..9) ⇒ 11/16 (cũ 9/14). 夺魂箭 lv1 với 金钱镖: biên scale `11·175/100=19`, `16·175/100=28` ⇒ roll trong `[19,28)`, tối đa 27.
- `damage_roll` (combat.rs): nửa mở `[lo,hi)` = `nMin + g_Random(nMax-nMin)` (KNpc.cpp:2141; `g_Random(n)` = 0..n-1); `lo=max(min,1)`, `hi=max(max,lo)`, `hi==lo` ⇒ `lo` (gồm min>max ⇒ min, như trước). Caller đã rà: `listen.rs` đánh thường (base_dmg), `skill_formula_damage` (2 nhánh: scale-enhance và `_v` script), quái đánh người (`combat.rs` `npc.min_dmg..max_dmg`) — tất cả đều là roll damage, không có caller tiền rơi (tiền rơi dùng `roll_money_drop` riêng) nên đổi ngữ nghĩa hàm chung. Hệ quả: 45 lv1 = roll `[20,75)` tối đa 74; quái 2..N roll tối đa N−1.
- Vẫn ngoài phạm vi (không có trường trong engine): `m_CurrentMeleeEnhance`/`RangeEnhance`/`HandEnhance` (KNpc.cpp:2498-2514), `AddPhysicsDamage`, và `weapondamageenhance_p` chỉ-trên-vũ-khí (engine áp `dmg_pct` attr 126 cho tổng base của mọi món đang mặc).
- Test: `player::tests::physical_base_damage_follows_set_npc_physics_damage_for_three_weapon_cases` (không vũ khí 5/5; 铁匕首 8/11; 金钱镖 11/16; đổi str/dex xác nhận cận chiến chỉ theo str, tầm xa chỉ theo dex, tay không theo str); `combat::tests::damage_roll_is_half_open_like_calc_damage` (20..75 chỉ ra 20..=74 và thật sự chạm cả hai đầu, `5..6` luôn 5, `9,4` ⇒ 9); `listen::tests::script_formula_damage_and_mana_apply_to_learned_active_skills_over_protocol` (45 lv1/5/10 khẳng định thêm `< max`; trang bị 金钱镖 ⇒ `damage_min/max = 11/16`, 夺魂箭 lv1 `dmg ∈ [19,27]` và bằng `damage_roll(19,28,…)`, 60 frame cho nhiều giá trị khác nhau). Kỳ vọng sửa do công thức mới: `player::tests::equip_and_unequip_applies_and_reverts_stats` (`base_dmg-1+4/7`), `tests/protocol_persistence.rs` kiểm tra mặc vũ khí (stat_term theo detail, delta = `stat_term + weapon − (str/5+1)`), `combat::tests::skill_formula_damage_groups…` (khoảng nửa mở).

### Số tính tay (từ `霹雳弹.lua`)

| lv | min = 10+10·lv | max = 48+27·lv | mana |
|---|---|---|---|
| 1 | 20 | 75 | 12 |
| 5 | 60 | 183 | 12 |
| 10 | 110 | 318 | 12 |

Cũng tính tay: 夺魂箭 lv1 = 75% (test: `base·175/100`, mana 16); 青木功 `floor(log10(lv+1)/2·60)`: lv1=9, lv9=30, lv10=31.

### Test chứng minh

- `lua_vm::tests::log10_shim_matches_lua4_base10_logarithm`: log10(1000)=3, log10(2)≈0.30103, log10(0.001)=−3, log10(100)=2.
- `lua_vm::tests::tangmen_formula_scripts_match_hand_calculation`: 霹雳弹 lv1/5/10 = (20,0,75)/(60,0,183)/(110,0,318), cost 12; 青木功 lv1/9/10 = 9/30/31.
- `lua_vm::tests::skill_tables_precompute_script_formulas_for_active_skills`: bảng `PlayerTables` khớp hằng số tay; 43/44/46/48/51/55/57 không có công thức; lv 0/21 ngoài bảng; tập fallback đúng 4 skill.
- `listen::tests::script_formula_damage_and_mana_apply_to_learned_active_skills_over_protocol` (nhân vật không trang bị, `damage_min==damage_max`): chiêu 45 chưa cộng điểm ⇒ `fail skill_not_learned` mana không đổi; sau `addskill 45` ở lv1/5/10, đòn trúng có `dmg == damage_roll(min,max,seed)` đúng bằng roll trong [min,max] của script, không cộng base (min/max là hằng tay; 45 lv1 ở frame đầu trúng = 27 ∈ [20,75]; trước fix kỳ vọng là `base+roll`), HP quái giảm đúng `dmg`, mana giảm đúng 12; 47 lv1 `dmg = base·175/100` (nhân vật test min==max==5 ⇒ 8), mana −16; 46 (bẫy) giữ `base+8`, mana −4. Hồi quy `tangmen_disciple_learns_all_skills…` và toàn bộ workspace vẫn xanh.

### Fallback (giữ công thức tạm, ghi nhận)

Lúc boot, 4 skill có `LvlSetting` liệt kê `physicsenhance_p` nhưng file script không có nhánh đó (ánh xạ không rõ, nên không bịa): **14 行龙不雨** (`saolin/行龙不雨.lua` chỉ có `physicsdamage_v`/`colddamage_v`/`skill_cost_v`), **194, 227, 228** (天罗地网 phụ, trỏ chung `小李飞刀.lua` chỉ có `physicsdamage_v`/`skill_cost_v`). Chúng giữ `base + lv·8`/mana 4; `eprintln!("skill formula fallback: …")` ghi mỗi lần boot; danh sách có trong `PlayerTables.skill_formula_failures` và được test khẳng định.

### Giới hạn còn lại

- `poisondamage_v` (漫天花雨/夺魂箭/双向箭/天罗地网), buff `add*damage_v` (55/57), bẫy `physicsdamage_v` (46) và các trường p2 (thời lượng/chu kỳ) chưa dùng — chưa có cơ chế DoT/buff.
- Công thức không chứa cooldown/tầm đánh; `TimePerCast`/`WaitTime`/`AttackRadius` vẫn lấy từ `Skills.txt` như trước (tầm đánh đã dùng `AttackRadius`, cooldown server chưa kiểm).
- LỆCH TẠM: `firedamage_v`/`colddamage_v`/`lightingdamage_v` (và `physicsdamage_v` script) là packet riêng chịu kháng hệ ở gốc (`CalcDamage`: `nDamage·(100−nRes)/100`, KNpc.cpp:2314); engine này chưa có bảng kháng của quái nên cộng thẳng không kháng. Thứ tự scale-trước-roll của nhóm enhance đã đúng gốc; yêu cầu trang bị phi tiêu (`EqtLimit`) đã kiểm ở M2.6c.
- Hiệu ứng sprite thuộc M2.6b, không chạm client.

## M5.1 — hẹn giờ theo nhân vật (`SetTimer` / `StopTimer` / `GetRestTime`)

### Ngữ nghĩa đã chốt (bằng chứng)

Script repo (`data/server/script`, grep toàn bộ) chỉ có hai file chạm hẹn giờ trong luồng thật; nguồn C++ gốc (`original-jxonline-minhphung/shared/Core/Src`) cho đúng ngữ nghĩa engine:

| Hàm | Bằng chứng script repo | Ngữ nghĩa gốc (C++) |
|---|---|---|
| `SetTimer(frames, id)` | `两湖区/巴陵县/npc/巴陵县_酒店老板对话.lua:26` `SetTimer(14400, 1)` (nhận rượu, ngay sau `SetTask(3, 6)`) | `LuaSetTimer` (`ScriptFuns.cpp:1088`): cần ≥2 tham số; `KPlayer::SetTimer` (`KPlayer.cpp:965`) bỏ qua nếu `frames == 0` hoặc `id == 0` (không huỷ hẹn giờ cũ); ngược lại `KTimerTaskFun::SetTimer` ghi `interval = frames`, `deadline = GameTime + frames`, `id`. **Một ô duy nhất mỗi nhân vật**: gọi lại (cùng id hay id khác) ghi đè. Đơn vị = **frame** (18 frame/giây, cùng nhịp `TICK` của server; `server1/script/global/timerhead.lua`: `FramePerSec = 18`; 14400 frame = 800 giây) |
| `StopTimer()` | `tw_ontime.lua:5`, `武当派/十方殿/npc/wd_ontime.lua:5` (đầu hàm `OnTimer`) | `KPlayer::CloseTimer` xoá ô (id, deadline, interval) |
| `GetRestTime()` | `巴陵县_酒店老板对话.lua:32` `Say("…"..GetRestTime(), 0)` (task 3 = 6 nhưng task 13 chưa = 1) | `max(deadline − GameTime, 0)` tính bằng frame (số nguyên; không có hẹn giờ ⇒ 0) |
| callback | không truyền hàm: tên cố định **`OnTimer`**, file script tra từ `settings/TimerTask.txt` theo `id` (`KTimerTaskFun::GetTimerTaskScript`, `g_PlayerTimerCallBackFun` → `ExecuteScript(file, "OnTimer", 0)`). Repo: id 1 → `两湖区/巴陵县/npc/tw_ontime.lua` (`SetTask(13, 1)`), id 2 → `武当派/十方殿/npc/wd_ontime.lua` (`SetTask(16, 1)`), id 3–7 là mission/PK/稻香村/龙泉村 (script repo không gọi `SetTimer` cho các id này) | |

- **Lặp tự động**: `KTimerTaskFun::Activate` mỗi frame, khi `deadline ≤ GameTime`, đặt ngay `deadline = GameTime + interval` RỒI mới gọi callback; vì thế callback phải tự `StopTimer()` (cả hai `OnTimer` của repo đều làm) — đây là lý do script có dòng `StopTimer()` đầu hàm. Đã cài đúng thứ tự này.
- Bản server1 (chỉ đọc) của cùng quest khác hẳn repo: dùng `GetByte/SetByte(GetTask(38)…)`, `GetTimerId()`, `GetRestSec(1)`, `SetTimer(1 * CTime * FramePerSec, 1)` (`CTime = 600`, tức 10800 frame), và hàm thêm kiểu `TM_SetTimer`/`GetRestTime(i)` ở script khác. Không port các hàm đó: repo chạy script repo (`SetTimer(14400, 1)`, `GetRestTime()`), chữ ký hai bên cùng `SetTimer(frames, id)`.
- Mission timer (`TM_*`, `GetMissionV`…) KHÔNG đụng (M5.2).

### Cơ chế state + persist (không đổi schema)

- State: `CharacterStats.timer: Option<RoleTimer { id, interval, deadline }>` (`player.rs`), `deadline` theo đồng hồ `world.frames`. Script thấy đồng hồ qua `ScriptPlayerView.now` (thêm trường; mọi nơi dựng view đều điền).
- Persist: dùng đúng ID dành sẵn của gốc trong `tasks` JSON — `220` = id hẹn giờ, `221` = số frame còn lại (`TASKVALUE_TIMERTASK_TAST/RESTTIME`, `KTaskFuns.h:19-20`). `snapshot(role, now)` ghi `220/221` từ `timer` (rest = `max(deadline − now, 1)`); `load_role` rút `220/221` khỏi `stats.tasks` vào `timer` (`restore_timer`, deadline = `now_login + rest`), nên `GetTask(220)` trong script là 0 và `StateSig.tasks` không nhiễu. `StateSig` có thêm `timer` để `talk`/`choose` chỉ đặt hẹn giờ vẫn được commit+persist. Tasks JSON đủ biểu đạt (id + rest), nên không đổi schema/migration.
- Callback xác định lại sau relog bằng `id` → `PlayerTables.timer_scripts` (nạp từ `settings/TimerTask.txt` ở boot), không cần lưu đường dẫn script.
- Thời gian relog giống gốc (`KTimerTaskFun::SaveTask/LoadTask`): lúc offline hẹn giờ **đóng băng** (lưu phần còn lại, nạp lại tính từ lúc login). Sai số: tới mức một chu kỳ lưu (persist chạy mỗi lần commit/logout/save_pending); `rest` lưu tối thiểu 1 (gốc lưu 0 và mất hẹn giờ nếu vừa tới hạn — lệch có chủ đích để không mất nhiệm vụ).
- Lệch có chủ đích: gốc không lưu `interval`, sau relog `interval = 0` (callback không `StopTimer` sẽ bắn mỗi frame). Ở đây `interval = rest` lúc lưu.

### Điểm bắn callback + giao thông điệp

- `listen.rs::tick_role_timers`, gọi mỗi frame trong vòng tick chính ngay trước `tick_npcs`, dưới khoá `accounts` (thứ tự khoá `accounts` → `root` như `run_role_script`). Role online có `timer.deadline ≤ now` → ghi đè `deadline = now + interval` (trên bản `before`), chạy `OnTimer` qua `run_view_script` (phần chạy script tách ra từ `run_role_script`, dùng chung, cùng xử lý `warped`), commit bằng `commit_change` (persist; lỗi lưu ⇒ rollback `before`, thử lại frame sau, thông điệp không bị phát). Script lỗi/thiếu `TimerTask` id ⇒ chỉ log stderr, hẹn giờ vẫn rearm (không vòng lặp lỗi mỗi frame).
- Thông điệp: `Msg2Player` (+ nội dung `Say`/`Talk` nếu có) → `role.pending_msgs`, `stat_dirty = true`; client đã poll `npcs` định kỳ (`flush_pending` ở `npcs`/`move`/`jump`/`chat`) nên tới đúng client của nhân vật đó qua kênh cũ — không thêm kênh mới. `bag_changed`/`skills_changed`/`warped` đi qua `pending_events`/`pending_warp` như các đường tick khác. Không mở hộp thoại từ callback.

### Test

- `lua_vm::tests::timer_functions_set_replace_stop_and_report_rest_frames`: `SetTimer` ghi `(id, interval, now+frames)`; `GetRestTime` giảm dần 50 → 1 → 0, không âm, `Say("rest:"..GetRestTime())` ra `rest:50` (số nguyên); gọi lại cùng id thay deadline; `SetTimer(0,…)`/`SetTimer(…,0)` no-op; id khác thay ô; `StopTimer` xoá, `GetRestTime` = 0.
- `player::tests::timer_persists_as_rest_frames_and_restores_relative_to_new_clock`: roundtrip `220/221`, rest ≥ 1, `restore_timer` rút khỏi `tasks`.
- `listen::tests::wine_quest_timer_fires_from_tick_survives_relog_and_delivers_message`: chuỗi thật qua giao thức `talk` NPC 酒店老板 (task 3 = 4 + ba nguyên liệu) → task 3 = 6, hẹn giờ `(1, 14400, 15400)`, DB có `220=1, 221=14400`; `talk` lại ở frame 1100 hiện `14300`; `quit` ở frame 2000 (rest 13400), login lại ở frame 90000 (deadline `103400`); tick ở `103399` không bắn; ở `103400` bắn `tw_ontime.lua`: task 13 = 1, hẹn giờ xoá (`StopTimer`), 1 thông điệp tới client qua lệnh `npcs`; DB không còn `220/221`; tick tiếp không bắn thừa; `talk` lại → task 3 = 8 + `AddEventItem("蓬莱春")`. Tiến đồng hồ bằng `world.frames.store` (không ngủ thật), gọi trực tiếp `tick_role_timers` — cùng hàm vòng tick chính gọi.
- `listen::tests::timer_repeats_by_interval_until_stopped_and_each_role_is_independent`: script không `StopTimer` bắn đúng ở `110`, `120` (rearm `now + interval`), không bắn ở `109`/`115`; role khác không có hẹn giờ không bị đụng; xoá hẹn giờ ⇒ không bắn; id không có trong `TimerTask.txt` ⇒ không bắn nhưng rearm.
- Hồi quy: toàn bộ `cargo test` xanh (gameserver 112 unit + 10 protocol_persistence).

### Giới hạn còn lại

- `tick_role_timers` chỉ test ở tầng in-process (đồng hồ giả); test giao thức qua tiến trình server thật không đợi được 14400 frame (≈ 13 phút) nên không chạy.
- `GetCurTimerId` (C++ `LuaGetCurTimerId`) chưa đăng ký — script repo không gọi.
- Id 3–7 của `TimerTask.txt` (mission/PK/稻香村/龙泉村) đã nạp nhưng không có đường `SetTimer` tới chúng trong script repo (script 稻香村/龙泉村 chỉ có ở server1).
- Lúc `pending_close` (DB lỗi khi ngắt kết nối) hẹn giờ lưu theo rest tại thời điểm đó.

## M5.2 — API mission cấp world (MissionV, timer mission, người chơi mission, NPC thế giới)

Phạm vi: chỉ cài API mà script repo thực sự gọi tới trong `data/server/script` (grep toàn bộ, kể cả `Include` — ba script `missions/宋金战场pk战/*` đều `Include("宋金战场头文件.lua")`, file này **không có trong repo**, nên `cb_include` bỏ qua và các hằng `MS_*`/`TIMER_*` là `nil` nếu chạy trực tiếp; test dùng root tạm chép nguyên ba script repo + một file hằng thử nghiệm). Không sửa script mission gốc, không nạp map, không thêm gameplay chiến trường.

### Kiểm kê hàm → file:line gọi → ngữ nghĩa C++

| Hàm | Script repo gọi (file:line) | Cách script dùng | Ngữ nghĩa gốc C++ / bằng chứng |
|---|---|---|---|
| `GetMissionV(Vid)` | `missions/宋金战场pk战/宋金战场消息触发器.lua:3,25`; `赛程总时间触发器.lua:4` | đọc trạng thái mission `MS_STATE=1`, số chết `3/4`; so sánh `if State == 0`, nối chuỗi | `LuaGetMissionValue` (`ScriptFuns.cpp:3817`): cần ≥1 arg; `nValueId > 0` mới đọc, ngược lại trả `0`; giới hạn `MAX_MISSION_VALUE_COUNT=100` (`KMission.h:99`). Gốc thực dùng `SubWorld[..].m_MissionArray.GetMissionValue` (`ScriptFuns.cpp:3831`; `KMissionArray.h:42`) — cấp SubWorld, **không có tham số mission id** |
| `SetMissionV(Vid,Value)` | `宋金战场pk大战.lua:6,7,12,33-38`; `赛程总时间触发器.lua:12` | đặt cờ trạng thái/báo danh/`MS_KEY=7`, xoá value 1..6 khi `EndMission` | `LuaSetMissionValue` (`ScriptFuns.cpp:3798`): cần ≥2 arg; `Vid < 0` bỏ; lưu vào mảng 100 phần tử (`KMissionArray.SetMissionValue`, `ScriptFuns.cpp:3813`; `KMissionArray.h:35`) |
| `StartMissionTimer(mid,tid,frames)` | `宋金战场pk大战.lua:5,29` | `StartMissionTimer(1,4,TIMER_1)` (20 frame), `StartMissionTimer(1,5,TIMER_2)` | `LuaStartMissionTimer` (`ScriptFuns.cpp:4007`): cần ≥3 arg; `mid<0||tid<0||time<0` bỏ; tìm `KMission` theo id, thêm `KTimerTaskFun`, `SetTimer(time,tid)`. `SetTimer(0,..)` đóng timer (`KTaskFuns.h:46-54`) |
| `StopMissionTimer(mid,tid)` | `宋金战场pk大战.lua:39,40`; `宋金战场消息触发器.lua:12` | huỷ timer 4/5 khi EndMission, timer 1 khi kết thúc | `LuaStopMissionTimer` (`ScriptFuns.cpp:3973`): cần ≥2 arg; tìm timer theo `tid`, `CloseTimer()` + xoá khỏi `m_cTimerTaskSet` |
| `GetMSRestTime(mid,tid)` | `宋金战场消息触发器.lua:25` | `floor(GetMSRestTime(1,5)/20)` nối chuỗi báo giờ còn lại | `LuaGetMissionRestTime` (`ScriptFuns.cpp:1137`): cần ≥2 arg; tìm mission + timer; `rest = (now > deadline) ? 0 : deadline - now` (`KTaskFuns.h:64-68`), `KMission::GetTimerRestTimer` (`KMission.h:277`) |
| `CloseMission(mid)` | `赛程总时间触发器.lua:13` | `CloseMission(1)` khi hết giờ | `LuaCloseMission` (`ScriptFuns.cpp:3945`): cần ≥1 arg; nếu mission tồn tại thì chạy `EndMission` từ `missions.txt`, `StopMission` (xoá values/timers/players, `KMission.h:288`) rồi remove mission |
| `Msg2MSAll(mid,str)` | `宋金战场pk大战.lua:48`; `宋金战场消息触发器.lua:11,20,26`; `赛程总时间触发器.lua:11` | gửi thông báo cho người trong mission (dòng `:11` gọi 1 tham số chuỗi) | `LuaMissionMsg2All` (`ScriptFuns.cpp:4223`): lấy số ở arg1 làm mission id, chuỗi arg2; tìm `KMission`, gọi `pMission->Msg2All` (`KMission.h:169-190`) chỉ gửi cho các phần tử trong `m_MissionPlayer` qua `KPlayerChat::SendSystemInfo`, không broadcast toàn server. Gọi 1 tham số chuỗi ⇒ mission id 0 / thiếu chuỗi ⇒ no-op như gốc |
| `GetNextPlayer(mid,idx,group)` | `宋金战场pk大战.lua:15` | `idx, pidx = GetNextPlayer(1,idx,0)` trong vòng 500, dừng khi `idx == 0`; sau đó `if pidx > 0 then PlayerIndex = pidx; SetFightState(1) end` | `LuaGetNextPlayer` (`ScriptFuns.cpp:4160`): cần ≥2 arg; trả 2 số `(slot idx, playerIndex)`; `KMission::GetNextPlayer` (`KMission.h:193-211`) duyệt slot đang dùng, lọc group nếu `group != 0`, hết thì trả `(0,0)` |
| `GameOver()` | `宋金战场pk大战.lua:41` | gọi trong `EndMission` sau khi xoá MissionV/timer | **Không phải hàm engine C++** (`ScriptFuns.cpp` không có `"GameOver"`; `data/parity/functions.csv:287` xếp `script_defined`); gốc định nghĩa trong `宋金战场头文件.lua` (vắng ở repo; bản tham khảo `server1/script/missions/宋金战场pk战/宋金战场头文件.lua:65` lặp `GetNextPlayer` rồi reset người chơi/dịch chuyển về thành). Lát này đăng ký hook engine tối thiểu: dọn mission state của mission context hiện tại; phần gameplay người chơi chờ tier sau |
| `RevivalAllNpc()` | `宋金战场pk大战.lua:8` | gọi trong `InitMission` | `LuaRevivalAllNpc` (`ScriptFuns.cpp:4110`) → `KSubWorld::RevivalAllNpc` (`KSubWorld.cpp:1366-1400`): duyệt **mọi** NPC không phải player trong SubWorld, `ExecuteRevive()` (`DoRevive`/`Revive` + `RestoreNpcBaseInfo`, `KNpc.cpp:1392,5033,5340`), không chỉ NPC đang `Dead` |
| `AddNpc(template,level,world,x,y)` | `GMScript.lua:51` (gọi thật); `ServerScript.lua:11-12` chỉ trong comment | gán `NpcIndex = AddNpc(Npctemp, Level, worldindex, x, y)`, kiểm `NpcIndex > 0` | `LuaAddNpc` (`ScriptFuns.cpp:2008`): cần ≥5 arg; arg1 là số template hoặc tên (tra `NpcS.txt` `FindRow-2`); level<0 ⇒1; `NpcSet.Add`; trả `NpcIndex` |
| `GetMSPlayerCount(mid,group)` | `宋金战场消息触发器.lua:19` | nối vào chuỗi báo quân số hai bên `(1,1)`/`(1,2)` | `LuaMissionPlayerCount` (`ScriptFuns.cpp:4271`): `group=0` tính tất cả, khác 0 đếm phần tử cùng group (`KMission.h:238-249`) |
| `PutMessage(str)` | `宋金战场pk大战.lua:28` | gọi trong `RunMission` sau vòng `GetNextPlayer` | `LuaSendMessageInfo` (`ScriptFuns.cpp:389`): hiển thị `UI_MSGINFO` cho người chơi hiện tại; ở đây đẩy vào `outcome.messages` như `Msg2Player` |
| `GetName()` | `宋金战场pk大战.lua:46` | `GetName().."退出了战场"` trong `OnLeave` | `LuaGetPlayerName` (`ScriptFuns.cpp:2804`) → `GetPlayerIndex(L)` (`ScriptFuns.cpp:3305`) đọc global Lua `PlayerIndex`; thiếu/≤0 trả nil. Ở đây đọc global `PlayerIndex` mỗi lượt chạy script; chỉ có global hợp lệ mới trả `ScriptPlayerView.name`, thiếu ⇒ chuỗi rỗng an toàn |
| `SetLogoutRV(0)` | `宋金战场pk大战.lua:47` | `OnLeave` đặt 0 | `LuaSetPlayerRevivalOptionWhenLogout` (`ScriptFuns.cpp:4494`): `GetPlayerIndex(L)` rồi `SetLoginType(0/1)`; ở đây đọc global `PlayerIndex`, thiếu/≤0 hoặc view rỗng ⇒ no-op; có thì ghi cờ in-memory `CharacterStats.logout_rv` (giữ mức M5.2: chưa nối hành vi login-type ngoài cờ này, chưa persist) |

- Đã grep toàn `data/server/script`: tất cả 11 hàm trong kiểm kê planner (9 mission + `GameOver` + `RevivalAllNpc`, thêm `AddNpc`) đều **có script gọi**; ngoài ra 4 hàm `GetMSPlayerCount`, `PutMessage`, `GetName`, `SetLogoutRV` cũng được chính ba script hoặc `GMScript.lua` gọi nên đã cài để ba script không còn `fail lua`. **Không có hàm nào trong danh sách planner bị bỏ vì không script nào gọi.**
- Hàm mission lân cận **chưa cài vì script repo không gọi**: `OpenMission`/`RunMission` (engine API; ba script chỉ định nghĩa hàm cùng tên, không script repo nào gọi engine), `AddMSPlayer`, `RemoveMSPlayer`, `Msg2MSGroup`, `Msg2MSPlayer`, `SetGlobalMissionValue`/`GetGlobalMissionValue`. Hệ quả: chưa có luồng runtime thêm người chơi vào `MissionState`; danh sách players hiện chỉ được nạp qua helper Rust `MissionState::add_player` (dùng cho test và cho mission manager tương lai).

### Mô hình state world + callback timer

- `lua_vm::MissionState` (trong `bins/gameserver/src/lua_vm.rs`), nằm trong `World.missions: Mutex<MissionState>` (`bins/gameserver/src/listen.rs`) — khởi tạo rỗng trong `serve`/`test_world`, **không nằm trong `CharacterStats`, không ghi DB**. Restart server reset mission state (chấp nhận như gốc).
- `MissionState` = `BTreeMap<(world, mission_id), Mission>`: mọi lookup/ghi (`mission`, `mission_mut`, `set_value`, `get_value`, `start/stop/rest/has_timer`, `add_player`, `next_player`, `player_count`, `close_mission`, `recipients`) nhận `world`; callback lua_vm lấy world từ `ctx.player.world`, vòng tick dùng world trả về từ `due_timers`. Nhờ vậy mission id 1 ở hai world khác nhau không dùng chung values/timers/players/Msg2MSAll.
  - `Mission.world`: world sở hữu (trùng khóa), giữ để tương thích.
  - `Mission.values: HashMap<value_id, i32>` — MissionV giới hạn `0..99` như `MAX_MISSION_VALUE_COUNT`; `SetMissionV` chỉ nhận `Vid >= 0`, `GetMissionV` trả `0` khi `Vid <= 0` hoặc chưa có mission.
  - `Mission.timers: Vec<MissionTimer { id, interval, deadline }>` — deadline theo frame `world.frames` (cùng `player.now` của M5.1). `StartMissionTimer` đặt `deadline = now + frames`, thay timer cùng id nếu gọi lại; `frames == 0` no-op. `StopMissionTimer` bỏ timer theo id. `GetMSRestTime` = `deadline.saturating_sub(now)` (về 0, không âm).
  - `Mission.players: Vec<MissionPlayer { player_index, group }>` theo thứ tự gia nhập; `GetNextPlayer(mid, idx, group)` trả `(vị trí 1-based, player_index)` sau `idx`, lọc group nếu khác 0, hết trả `(0,0)`; `player_index` bản server là `character_id`.
- Ngữ cảnh mission trong Lua: `ScriptWorldEnv { missions: &mut MissionState, mission_id, npc_templates, next_npc_id }`. `run_view_script` (script role/NPC) dùng `mission_id = 1` (mission duy nhất trong repo); `tick_mission_timers` truyền mission id của timer. `run_script`/`run_script_with_items` cũ giữ nguyên chữ ký, tạo `MissionState` tạm rỗng; API mới là `run_script_with_env`.
- Callback timer mission (`listen.rs::tick_mission_timers`, gọi mỗi frame ngay sau `tick_role_timers`, dưới khoá `accounts`): `MissionState::due_timers(now)` **rearm `deadline = now + interval` trước** rồi trả `(world, mission_id, timer_id)` giống `KTimerTaskFun::Activate` (`KTaskFuns.cpp:117-132`); script lấy từ `PlayerTables.timer_scripts` (`settings/TimerTask.txt`, id 4 → `宋金战场消息触发器.lua`, id 5 → `赛程总时间触发器.lua`), chạy `OnTimer` qua `run_script_with_env` với `mission_id` tương ứng (`g_MissionTimerCallBackFun`, `KMission.cpp:51-60`). Lỗi script chỉ log stderr, timer vẫn đã rearm. Callback có thể `StopMissionTimer`/`CloseMission` xoá timer/mission; timer đã bị xoá không bắn lại.
- `Msg2MSAll`: callback kiểm mission `(world, mission_id)` tồn tại, đẩy `(world, mission_id, text)` vào `ScriptOutcome.mission_messages`; `listen::deliver_mission_messages` gửi vào `role.pending_msgs` (cùng kênh pending hiện có) chỉ cho role online có `character_id` nằm trong `Mission.players` **và** `role.world == world` (nếu world != 0); không broadcast toàn server. Script role/NPC gọi `Msg2MSAll` qua `run_role_script` cũng được giao sau khi chạy; timer mission giao ngay trong `tick_mission_timers`.
- `CloseMission(mid)` xoá `Mission` khỏi map (values + timers + players), không đụng mission khác. `GameOver()` xoá mission theo `mission_id` ngữ cảnh hiện tại.
- `AddNpc`: callback kiểm template (số id hoặc tên trong `NpcS.txt`) qua `NpcTemplateTable` mới thêm `name`/`find_by_name`/`action_script` (đọc cột `ActionScript` theo header `NpcS.txt` thật, cột 31 0-based: `KNpcTemplate.cpp:168`), cấp id từ `World.next_npc_id`, push `AddNpcRequest` vào outcome; `apply_world_effects` tạo `NpcInstance` bằng `combat::build_dynamic_npc` gán `script = tpl.action_script` (như `KNpc::LoadDataFromTemplate` `KNpc.cpp:4678`) rồi thêm vào `World.npcs`. NPC động không persist. `SetNpcCurCamp`/`SetNpcScript` không cài (GMScript có gọi `SetNpcCurCamp` nhưng ngoài phạm vi mission; xem giới hạn).
- `RevivalAllNpc`: callback ghi world hiện tại của view (`ctx.player.world`) vào outcome; `apply_world_effects` reset **mọi** NPC cùng world đó (không lọc `Dead`): `hp = hp_max`, `x/y = spawn_x/spawn_y`, xoá `aggro`/`patrol_target`, `state = Stand`, `next_patrol_tick = now + 54`; giữ nguyên trường template (`script`, `kind`, `level`, `template`, `name`...) như `DoRevive`/`Revive`/`RestoreNpcBaseInfo` gốc.
- `GetName`/`PutMessage`/`SetLogoutRV`: `ScriptPlayerView` có thêm `name`; `GetName`/`SetLogoutRV` đọc global Lua `PlayerIndex` (script `OnLeave(RoleIndex)` gán `PlayerIndex = RoleIndex` như `宋金战场pk大战.lua:45`) mỗi lượt gọi: thiếu/≤0 hoặc view rỗng ⇒ `GetName` trả chuỗi rỗng, `SetLogoutRV` no-op; có ⇒ dùng view đó, `SetLogoutRV` ghi cờ in-memory `CharacterStats.logout_rv` (không DB); `PutMessage` đẩy message vào outcome người chơi hiện tại. `CharacterStats.logout_rv` đi theo `ScriptPlayerView.stats` → `RoleSnapshot.stats` → `role.stats` (in-memory, không thêm cột DB).
- Lệch có chủ đích so với C++: (1) `GetMissionV/SetMissionV` gốc nằm ở `SubWorld.m_MissionArray` (một bộ value dùng chung theo SubWorld, không có mission id); lát này theo yêu cầu M5.2 tách `Mission.values` theo mission id và chọn mission id bằng ngữ cảnh thực thi (mặc định 1) — vẫn cấp world, dùng chung cho mọi người chơi trong server. (2) `StartMissionTimer` tự tạo `Mission` nếu chưa có (gốc cần `OpenMission` trước; `OpenMission` không được script repo gọi nên không cài). (3) `CloseMission` chưa gọi `EndMission` từ `missions.txt` như gốc; chỉ xoá state (mission manager/map thuộc tier sau). (4) `GameOver` là hook engine dọn mission context, không reset người chơi/teleport như bản script `server1`. (5) `RevivalAllNpc` reset mọi NPC trong world hiện tại của view (không quét mọi SubWorld). (6) `StartMissionTimer` cùng `timer_id` thay timer cũ; gốc thêm mục mới vào mảng rồi `Stop`/`GetData` tìm mục đầu tiên — script repo không gọi trùng id.

### Test đã thêm

- `lua_vm::tests::real_songjin_mission_scripts_run_without_lua_failures`: root tạm chứa **ba file script repo nguyên byte** (GBK) + file hằng header thử nghiệm; chạy `InitMission` → `GetMissionV/SetMissionV` (`value 1=1`, `MS_KEY=7` random), timer 4 `(interval 20, deadline 120)`, `RevivalAllNpc` outcome world 53, `Msg2Player`; thêm 2 player vào mission rồi `RunMission` → value 1=2, `GetNextPlayer` duyệt hết và dừng, `SetFightState(1)`, `PutMessage`, timer 5 deadline 180; `宋金战场消息触发器.lua::OnTimer` ở state 2 (`ReportBattle` dùng `GetMissionV(3/4)`, `GetMSRestTime(1,5)`) và state 1 (`ReportMemberState` dùng `GetMSPlayerCount(1,1/2)`, assert đủ chuỗi `宋、金双方当前总人数为:1, 1`); `宋金战场pk大战.lua::OnLeave(101)` (global `PlayerIndex=101`) trả tên `Hero`, `SetLogoutRV(0)` hạ `pv.stats.logout_rv` 1→0, `Msg2MSAll` 1 message; state 3 `Msg2MSAll("战役结束!")` một tham số là no-op và `StopMissionTimer(1,1)` xoá timer 1; `赛程总时间触发器.lua::OnTimer` gọi `Msg2MSAll`, `SetMissionV(MS_STATE,3)`, `CloseMission(1)` → chỉ mission 1 bị xoá, mission 2 còn value/timer; tạo lại mission 1 rồi `EndMission` → xoá value, `StopMissionTimer(1,4/5)`, `GameOver()` xoá mission 1, mission 2 nguyên vẹn. Không lời gọi nào còn `fail lua`.
- `lua_vm::tests::mission_values_are_world_level_per_mission_id_and_separate_from_tasks`: `SetMissionV(1,5)`/`SetMissionV(1,9)` ở hai ngữ cảnh mission 1/2 độc lập; `GetTask(1)` khác giá trị MissionV; `GetMissionV` trả đúng theo mission id, không lẫn task nhân vật.
- `lua_vm::tests::mission_state_is_keyed_by_world_and_mission_id`: cùng mission id 1 ở world 53 và 25 có value (`5`/`9`), timer (`50` mỗi bên), players (`101`/`202`), `GetMSPlayerCount`, `GetNextPlayer`, `Msg2MSAll` (outcome mang world tương ứng) và `CloseMission(1)` độc lập; đóng ở world 53 không xoá world 25.
- `lua_vm::tests::getname_and_set_logout_rv_read_global_player_index`: không có global `PlayerIndex` ⇒ `GetName` rỗng, `SetLogoutRV(0)` no-op (cờ giữ 1); có `PlayerIndex=101` ⇒ `GetName` trả `Hero`, `SetLogoutRV(0)` hạ cờ 1→0; view rỗng dù có `PlayerIndex` vẫn rỗng/no-op (không sửa nhân vật giả).
- `lua_vm::tests::mission_timers_next_player_close_and_game_over_are_isolated`: `StartMissionTimer` hai mission; `GetMSRestTime` giảm 50/80 → 40/70 → 0/30 theo `now`; `StopMissionTimer(1,5)` chỉ huỷ timer 1, timer mission 2 còn; `GetNextPlayer` trả `1:101`, `2:202`, hết `0:0`, lọc group 1 chỉ `1:101` rồi `0:0`; `CloseMission(1)` không đụng mission 2/3; `GameOver()` ở context mission 2 chỉ xoá mission 2, mission 3 còn.
- `listen::tests::mission_timer_tick_rearms_to_players_in_same_world_and_stops`: tick giả lập như test M5.1, script `OnTimer` tăng MissionV + `Msg2MSAll` + tự `StopMissionTimer` ở lần 2; không bắn trước hạn `109`, bắn tại `110` (rearm `120`, rest trong callback = `10`), `Msg2MSAll` chỉ tới 2 role cùng world nằm trong mission (không tới role ngoài mission, không tới role cùng mission nhưng khác world), bắn lần 2 tại `120` rồi tự huỷ, `130` không bắn thêm.
- `listen::tests::mission_same_id_in_two_worlds_keeps_values_timers_and_messages_separate`: cùng mission id 1 ở world 53/25, timer id 9 cùng hạn bắn cùng lượt nhưng mỗi world tăng value riêng (0→1 vs 10→11) và `Msg2MSAll` chỉ tới role cùng world trong mission (`w1` cho world 53, `w11` cho world 25, không lẫn).
- `listen::tests::add_npc_and_revival_all_npc_update_the_world_npc_list`: script `AddNpc(0,5,53,100,200)` → id > 0, `NpcInstance` xuất hiện trong `world.npcs` (template 0 `东北虎`, level 5, world 53, toạ độ 100/200, state `Stand`); `RevivalAllNpc()` reset cả NPC `Dead`, NPC sống bị thương/đã di chuyển/có aggro/patrol (hp về max, về spawn, state `Stand`, xoá aggro/patrol) và giữ nguyên `script`/`kind`/`level`/`template`; NPC cùng id ở world khác (25) không bị đụng.
- `listen::tests::add_npc_talker_copies_action_script_and_talks_over_protocol`: root tạm dùng nguyên header `NpcS.txt` thật, sửa một dòng thành `Kind=3`, `ActionScript=\script\talker.lua` (repo `NpcS.txt` thật có cột `ActionScript` ở index 31 nhưng mọi dòng đang trống nên fixture phải điền), `NpcTemplateTable::load` đọc đúng cột; `AddNpc` nghĩa là `build_dynamic_npc` gán `instance.script` đúng đường dẫn; `talk` qua giao thức chạy `main` của action script, ra `msg talker ok` và `ok talk` (không `fail no_script`).
- Hồi quy (lượt M5.2-fix): `cargo test -p gameserver` → 124 unit + 10 protocol_persistence pass (gồm các test mission chạy riêng trước gate); toàn workspace qua gate `~/harness/gates/verify.sh .`.

### Giới hạn còn lại

- Gameplay chiến trường Tống–Kim (nạp map, `OpenMission`/`AddMSPlayer`, đăng ký người chơi vào mission, báo danh, trả thưởng/dịch chuyển khi `GameOver`, `EndMission` khi `CloseMission`) chờ tier nạp map sau. Ở lát này `Mission.players` chưa có đường nạp từ script repo vì repo không gọi `AddMSPlayer`; test thêm trực tiếp qua `MissionState::add_player`.
- `GameOver` gốc là hàm Lua trong `宋金战场头文件.lua` vắng ở repo; hook engine hiện chỉ dọn mission state, không reset `SetCurCamp`/`SetTaskTemp`/`SetCreateTeam`/`SetDeathScript`/`SetRevPos`/`SetFightState(0)`/`SetPunish`/`SetPKFlag`/`NewWorld`. **Cập nhật M-mgr/M-songjin/M-songjin4:** header repo đã có `GameOver` Lua; các dòng còn thiếu `SetCreateTeam`/`SetPunish`/`SetPKFlag` vẫn cắt, riêng `SetDeathScript` đã khôi phục 4 dòng ở M-songjin4 (xem mục M-songjin4 cuối file).
- `SetLogoutRV` ghi cờ in-memory `CharacterStats.logout_rv` khi có global `PlayerIndex`, chưa nối hành vi login-type (`m_bUseReviveIdWhenLogin`) và chưa persist; `AddNpc` lấy `ActionScript` từ template nhưng chưa đặt camp (`SetNpcCurCamp`/`SetNpcScript` ngoài phạm vi), NPC động không persist; `RevivalAllNpc` chỉ scope world hiện tại của view; `GetName`/`SetLogoutRV` chỉ có một view người chơi trong `ScriptCtx` nên global `PlayerIndex` chọn view đó khi view hợp lệ, không tra cứu danh bạ nhiều role.
- `Msg2MSAll` với một tham số chuỗi (dòng `宋金战场消息触发器.lua:11`) là no-op như bản C++; `PutMessage` hiển thị như message người chơi hiện tại thay vì `UI_MSGINFO` của client.
- `Include("宋金战场头文件.lua")` vẫn là no-op khi chạy trực tiếp root repo (file vắng); bài test real-script dùng fixture header chỉ trong thư mục tạm, không sửa repo.

## M2.6b — hiệu ứng đạn chiêu chủ động 45 霹雳弹 / 47 夺魂镖 ở client

### Ánh xạ dữ liệu (chỉ đọc `data/client/settings/{Skills,Missles}.txt`, hai file khớp byte với bản server)

- Skill → missile: cột `ChildSkillId` của `Skills.txt` là **id missile** khi `MisslesForm=1` (`KMissleSkill::CreateMissle(.., m_nChildSkillId, ..)` → `g_MisslesLib[m_nChildSkillId]`, `original-jxonline-minhphung/shared/Core/Src/Skill/KMissleSkill.cpp:324,1031`). Đối chiếu dữ liệu: 74 skill có `SkillName` trùng `MissleName` của dòng `ChildSkillId`; 37 skill form-1 còn lại tên khác (biến thể `npc`/`伤害`/`炸开`…), không liên quan 45/47.
  - 45 霹雳弹: `MisslesForm=1, ChildSkillId=35` → `Missles.txt` id **35 霹雳弹**: `MoveKind=7` (Parabola), `Speed=16`, `LifeTime=60`, `MissleHeight=10`, `ColFollowTarget=1`, bay `AnimFile2=\spr\skill\唐门\tm_03_霹雳弹.spr` (`10,1,1` = 10 khung, 1 hướng, 1 tick/khung), nổ `AnimFile4=\spr\skill\天忍\mag_bz_huo1_爆炸效果.spr` (`6,1,2`).
  - 47 夺魂镖: `ChildSkillId=36` → id **36 夺魂镖**: `MoveKind=1` (Line), `Speed=18`, `LifeTime=25`, `ColFollowTarget=1`, bay `\spr\skill\唐门\tm_04_夺魂箭.spr` (`8,1,1`), **không có** sprite nổ.
  - Thứ tự trạng thái ảnh theo `KMissle` (`MS_DoWait, MS_DoFly, MS_DoVanish, MS_DoCollision`): `AnimFile2` = bay, `AnimFile4` = nổ khi chạm. `AnimFileInfo` = `tổng khung, số hướng, tick/khung` (`KMissle.cpp:155`), tick = 18/s (`GAME_FPS`).
- Sprite: **cả 3 file đã có sẵn trong repo** (`data/client/Spr/skill/唐门/tm_03_霹雳弹.spr`, `tm_04_夺魂箭.spr`, `data/client/Spr/skill/天忍/mag_bz_huo1_爆炸效果.spr`; số khung/hướng đúng khai báo, có test) → **không trích thêm từ pak** (0 file, 0 B).

### Điểm nối hiển thị

- Module mới `bins/client/src/skillfx.rs` (bảng `FxTable` nạp ở `setup`, system `skillfx::run`, hàng đợi `FxQueue` nằm trong `Sync`). Chỉ chiêu trong `FX_SKILLS = [45, 47]` có đạn; chiêu khác và đánh thường (53) giữ nguyên, không spawn gì.
- `main.rs` (điểm nối tối thiểu): `walk` ghi cast ngay lúc gửi `attack <id> <skill>` (`sync.fx.note_cast`, ~`main.rs:2619`); `network` khi nhận `hit`/`miss` của đúng NPC đó mới phát đạn (`sync.fx.on_reply`, ~`main.rs:1563,1572`) nên cast bị server từ chối (`fail ...`) không vẽ đạn; cast quá 2,5 s không khớp phản hồi thì bỏ. Giao thức/server không đổi (phản hồi `hit`/`miss` đã có id NPC đủ để ghép).
- Chuyển động: đường thẳng trong toạ độ scene từ vị trí người chơi tới NPC, `Speed` đơn vị/tick × 18 tick/s, tối đa `LifeTime` tick; đang bay thì bám vị trí hiện tại của NPC và nổ tại chỗ NPC (`ColFollowTarget=1`). Khi tới nơi: phát `AnimFile4` một lượt (6 khung × 2 tick) rồi biến mất; 47 không có ảnh nổ nên biến mất khi chạm. Độ cao `MissleHeight` đổi qua `scene_to_screen`. Vẽ phía trên sprite thế giới (z=120), dưới thanh máu.
- Đổi hành vi kèm theo: `walk` đứng bắn từ xa 360 đơn vị cho cả 47 (trước chỉ 45; 47 cũ đứng sát 88). Server đã cho phép tầm `AttackRadius 450 + 64`.

### Test

- `cargo test -p client`: 91/91 xanh, gồm 8 test mới `skillfx::tests`: đọc dòng thật của 45/47 từ file thật (sprite, speed, life, khung/hướng/interval, burst có/không); chiêu không có missile (53, 210, 43/44/46/48, 14/194/227/228, id lạ) không spawn; sprite tồn tại và khớp số khung; ghép cast↔phản hồi theo id NPC, hết hạn, giới hạn hàng đợi; tốc độ bay đúng `Speed`, chuyển sang nổ rồi kết thúc, vanish theo `LifeTime`, bám mục tiêu di chuyển.
- Mức kiểm chứng: logic dữ liệu/chuyển động có unit test; phần vẽ (Bevy) không có harness headless trong repo nên kiểm bằng ảnh chụp từ client thật bên dưới.

### Ảnh (local, `out/` gitignore, không commit)

- `out/shots/m2-skill45-effect.png`: 800x600, nhân vật lv20 đánh 白猪/梅花鹿 ở bãi quái Ba Lăng bằng 45; thấy quả cầu lửa nổ (`mag_bz_huo1`) đè lên mục tiêu cùng chữ sát thương/EXP, đồng thời có quả 霹雳弹 thứ hai ở trạng thái đang bay (log `Phase::Fly`; sprite gốc chỉ 11×10 màu xám nên rất mờ trên nền đất nâu, khó thấy hơn quầng nổ).
- `out/shots/m2-skill47-effect.png`: 夺魂镖 đang bay tới 白猪 (sprite phi tiêu sáng cạnh mục tiêu, sát thương `-8` vừa hiện).
- Cách chụp: server `JX_DB_PATH=<tạm>` cổng 0; tài khoản/nhân vật tạo qua giao thức (`register`/`login`/`createchar`); trong DB tạm đặt `level=20`, mana 300, `skills` có {45,47} cấp 1 và vị trí `53 51800 96700` (không dùng đường học chiêu của Đường Môn để khỏi phụ thuộc cốt truyện; không đụng DB thật). Client `JX_AUTOLOGIN` + hook chụp tạm (đã khôi phục, không commit): ép `active_skill`, chọn NPC hostile cách <330 đơn vị làm `attack_target` rồi chụp bằng camera render-target offscreen sau 0,35 s (47) / 1,1 s (45) kể từ lúc đạn xuất hiện (màn hình khoá ⇒ `JX_SHOT` surface ra ảnh đen như các lát trước). Log client không có `missing sprite`. Server dùng bản build riêng ở thư mục tạm để không đụng `target/` của worker song song.

### Giới hạn còn lại

- Chỉ 45/47 có hiệu ứng; các chiêu có missile khác (vd. 14, 194, 227, 228, chiêu phái khác) chưa nối vì chưa có ảnh chụp/kiểm sprite — thêm bằng cách mở rộng `FX_SKILLS` (bảng đã đọc đủ `Missles.txt`; chỉ hỗ trợ sprite 1 hướng, đạn nhiều hướng bị bỏ qua thay vì vẽ sai).
- `MoveKind=7` (Parabola) của 霹雳弹 hiện vẽ đường thẳng, chưa có độ cong theo `Zspeed/Zacc`; chưa vẽ vầng sáng `RedLum/GreenLum/BlueLum/LightRadius`, chưa phát âm thanh `SndFile2` / sound cast, chưa có knockback.
- Chữ sát thương/âm hit vẫn hiện ngay lúc server trả `hit` (không chờ đạn chạm đích).

## M2.6b-fix — entry cast bị `fail` còn sót trong hàng đợi đạn client

- Lỗi (verifier chỉ, mức CHECK): `walk` ghi mọi lượt gửi `attack <id> <skill>` vào `FxQueue.pending` (`main.rs:2619`), nhưng khi server trả `fail` (no_mana/too_far/dead/safe_zone…) thì entry **không bị xoá**. Trong 2,5 s TTL, một `hit`/`miss` khác cho cùng id NPC (đánh thường 53, hoặc đổi 45↔47) sẽ "tiêu thụ" entry của cast đã fail → vẽ đạn sai loại/từ vị trí cũ. Dễ gặp vì client chỉ chặn mana ≥ 4 khi giá thật của 45 là 12 và 47 là 16.
- Sửa: thêm `FxQueue::on_fail()` (`skillfx.rs`, cùng họ với `on_reply`, TTL-retain trước khi xoá). Vì server xử lý và phản hồi lệnh một phiên **theo thứ tự đã gửi**, và matcher `hit`/`miss` đang ghép FIFO theo id NPC, entry bị từ chối chính là entry pending **cổ nhất chưa được đáp** → xoá `pending[0]`, không cần biết fail reason; pending rỗng thì no-op. Nối tại `main.rs:1693` (đầu nhánh `else if f.in_game` đang map `fail ...` → hint), chỉ với dòng bắt đầu bằng `fail `; `fail blocked` đã tách ở nhánh riêng trước đó. Hiển thị msg hệ thống của các dòng `fail` không đổi.
- Ghi chú lệch so với gốc: comment quanh `Missile::aim` (và doc `MissileDef::follow_target`, chỗ dùng trong `skillfx::run`) trước ghi sai là "bám điểm hiện tại của NPC theo `ColFollowTarget`". Gốc: đạn bay thẳng theo `MoveKind`, `ColFollowTarget` chỉ gắn hiệu ứng nổ vào NPC bị trúng (`KMissle.cpp:1274`). Comment đã sửa đúng; **hành vi homing giữ nguyên** cho lát tối thiểu này (nợ kỹ thuật ghi ở mục giới hạn M2.6b).
- Test: `skillfx::tests::failed_cast_drops_oldest_pending_entry` — hai cast cùng id NPC (45 rồi 47), một lần fail → 45 bị loại, 47 còn nguyên và `hit` kế tiếp spawn đúng đạn 47; `fail` khi pending rỗng không panic; xoá hết rồi thì `hit` không spawn gì (không có launch).
- Gate: `cargo test -p client` → 92/92 xanh (91 cũ + 1 mới).

## M2.6c — server kiểm điều kiện trang bị của chiêu (`EqtLimit`) khi đánh

### Ngữ nghĩa đã chốt (bằng chứng)

- Gốc: `KSkill::CanCast` (`original-jxonline-minhphung/shared/Core/Src/KSkills.cpp:185-212`), cột `EqtLimit` (đọc ở `KSkills.cpp:1952`, mặc định **-2**). Chú thích gốc: `-2` không bị trang bị giới hạn; `-1` giới hạn **tay không**; `0..99` cần vũ khí **cận chiến** có `详细类别` (particular) đúng bằng số đó; `100..199` cần vũ khí **tầm xa** có particular = số − 100. So sánh: `nParticularType` (`KItemList::GetWeaponType` = detail của ô `itempart_weapon`, `-1` nếu trống; `GetWeaponParticular`) với `+MAX_MELEEWEAPON_PARTICULARTYPE_NUM (100)` khi vũ khí tầm xa, `-1` khi tay không; khác `m_nEquiptLimited` ⇒ `CanCast` trả `FALSE`. Chỉ áp cho người chơi (`IsPlayer`).
- Phân loại trong engine: `ItemInstance.detail` (cột `具体类别` của `meleeweapon.txt`/`rangeweapon.txt`: 0 cận chiến, 1 tầm xa — đã dùng cho `equip_slots_for_detail`/`stat_damage_term`) và `ItemInstance.particular` (cột `详细类别`, đã nạp sẵn ở `ItemCatalog::load`). `player::weapon_eqt_class`: không vũ khí ⇒ -1; detail 1 ⇒ particular+100; còn lại ⇒ particular. Không thêm phân loại mới.
- `rangeweapon.txt`: particular 0 = 金钱镖/少林枣仁镖/燕子镖/十字镖… (phi tiêu), 1 = 飞刀/钢飞刀/柳叶刀/雁尾刀…, 2 = 袖箭/足底针/精装袖箭/青峰钉…. `meleeweapon.txt`: particular 0 = 铁匕首/钢剑/青峰剑/龙泉剑… (kiếm), 1 = 腰刀/单刀/鬼头刀/雁翎刀… (đao), 2 = 棍, 3 = 枪, 4 = 锤, 5 = 刺/双刀.

### Bảng `EqtLimit` thật trong `Skills.txt` (server = client, byte giống nhau)

| EqtLimit | Nghĩa | Chiêu (SkillId 名) |
|---|---|---|
| -2 (244 dòng) | không giới hạn | gồm đánh thường 1/2/53 và toàn bộ tier 1 Đường Môn trừ 47: **43 唐门暗器, 44 唐门刀法, 45 霹雳弹, 46 刀刃机关, 48 心眼**, cùng 51, 54, 55, 57, 14, 187, 194, 227, 228, 253 |
| -1 | tay không | 148 七杀神拳 |
| 0 | cận chiến particular 0 (kiếm) | 158 剑飞惊天, 251 烟花 |
| 100 | tầm xa particular 0 (phi tiêu 金钱镖…) | **47 夺魂镖**, 235 追心箭npc |
| 101 | tầm xa particular 1 (飞刀…) | 50 追心箭, 249 小李飞刀, 250 小李飞刀子 |
| 102 | tầm xa particular 2 (袖箭…) | 58 天罗地网, 248 天罗地网npc |

- **44 唐门刀法 là -2 (không yêu cầu)** — và là chiêu bị động (SkillStyle 3), nên không đi vào đường attack; không bịa điều kiện "cần đao". Trong tier 1 Đường Môn chỉ **47** bị ảnh hưởng. Ca "cận chiến sai loại" được chứng minh bằng 158 (cần cận chiến particular 0: 铁匕首 qua, 腰刀 particular 1 fail) và 148 (tay không: cầm vũ khí fail), vì đó là các chiêu cận chiến duy nhất có `EqtLimit` thật trong dữ liệu.

### `HorseLimit`

- Gốc (`KSkills.cpp:217-237`): 0 không giới hạn, **1 không được cưỡi ngựa khi dùng**, **2 phải cưỡi ngựa**. Engine **chưa có trạng thái cưỡi** (không có `m_bRideHorse` tương đương, không có lệnh cưỡi; `horse.txt` chỉ nạp ở boot). Không tự chế hệ thống cưỡi: vì người chơi trong engine luôn không cưỡi, `HorseLimit=1` luôn thoả và `HorseLimit=0` không đổi; `HorseLimit=2` là giá trị duy nhất sẽ bị chặn, và **không dòng nào trong `Skills.txt` dùng 2** (test duyệt cả bảng và khẳng định mọi dòng ∈ {0,1}). Vì vậy **không lưu/kiểm HorseLimit** trong lát này (47/50/54/249/250 có `HorseLimit=1`, không ảnh hưởng). Khi thêm hệ thống cưỡi thì phải kiểm HorseLimit ở cùng điểm.

### Điểm kiểm và reason

- `bins/gameserver/src/player.rs`: `SkillDef.eqt_limit` (nạp từ cột `EqtLimit`, mặc định -2), `PlayerTables::skill_eqt_limit`, `weapon_eqt_class`, `eqt_limit_satisfied`, `CharacterStats::meets_skill_equip_limit` (đọc ô vũ khí `equipped[2]`).
- `bins/gameserver/src/listen.rs` handler `attack` (ngay sau `fail skill_not_learned`, **trước** `no_mana`, tính damage và mọi `role.stats.mana -=`): thiếu/sai vũ khí ⇒ `fail equip_limit\n`; không trừ mana, không đổi HP quái, không tạo giao tranh. Thứ tự: `safe_zone` → `skill_not_learned` → `equip_limit` → `no_mana` → `no_npc`/`too_far`… Đánh thường (1/2/53) bỏ qua kiểm tra này (và đều -2). Server là chốt chặn; client không đổi (hint `fail ...` generic, M2.6b-fix đã xoá entry đạn pending khi `fail`).
- Đổi hành vi có chủ đích: chiêu 47 tay không (trước đánh được) nay `fail equip_limit`; hai test cũ đã sửa (`tangmen_disciple_learns_all_skills…` giờ khẳng định `fail equip_limit` cho 47 tay không; `script_formula_damage_and_mana…` bỏ kỳ vọng 47 tay không, giữ ca 47 + 金钱镖 với `damage_roll(19,28)` và mana 16 như M2.6a-fix2).

### Test

- `listen::tests::skill_eqt_limit_gates_attack_by_weapon_class_over_protocol` (giao thức thật, trang bị qua lệnh `equip`/`unequip 2`, quái 1.000.000 HP): tay không ⇒ 47/50/158 `fail equip_limit` còn 148 (-1), 45, 44, 53 đánh được; 铁匕首 ⇒ 47/50/148 fail, 158/45 qua; 腰刀 ⇒ 158/47 fail, 44 qua; 金钱镖 ⇒ **47 qua với mana đúng 16**, 50/158/148 fail, 45 qua; 飞刀 ⇒ 50 qua mana 20, 47 fail; tháo hết ⇒ 47 fail, 148 qua. Mỗi `fail equip_limit` khẳng định chuỗi trả đúng `fail equip_limit\n` và HP quái + mana nguyên vẹn; mỗi ca qua khẳng định trúng làm giảm HP và mana giảm đúng công thức (`skill_effect.cost` / 4 mặc định; 47=16, 45=12, 50=20 là hằng tay). Chiêu chưa học vẫn `fail skill_not_learned` (trước equip_limit); đủ vũ khí nhưng 3 mana ⇒ `fail no_mana`.
- `listen::tests::skills_txt_eqt_limit_table_matches_original_semantics`: bảng `skill_eqt_limit` từ `Skills.txt` thật (47=100, 50/249/250=101, 58=102, 148=-1, 158=0, 43–46/48/1/2/53=-2, id lạ=-2); `weapon_eqt_class`/`eqt_limit_satisfied` đúng ví dụ gốc; mọi dòng `HorseLimit ∈ {0,1}`, mọi `EqtLimit ∈ {-2,-1,0..199}`.
- Phá thử (rồi hoàn lại): thay điều kiện kiểm bằng `false` ⇒ test giao thức fail ngay ca "tay không, 47".

### Giới hạn

- Kiểm tra `IsPhysical` + `GetCurActiveWeaponSkill` ở đầu nhánh (`KSkills.cpp:171-179`) không dựng lại (chiêu vật lý đánh thường đã cố định theo id 1/2/53).
- Chiêu npc (235, 248) chỉ ghi trong bảng; engine không có đường người chơi dùng chúng.

## M2.5-seed2 — Việt hoá tuyến tân thủ chính Ba Lăng (tiếp tục phần dở của worker trước)

- **Hoàn cảnh**: worker Claude trước chạm hạn mức 5 giờ, để lại thay đổi chưa commit ở `data/vi/overlay.tsv` (221 dòng thêm), `bins/gameserver/src/listen.rs` (test giao thức dạng closure), `bins/gameserver/src/lua_vm.rs` (1 khẳng định test) và `bins/gameserver/src/vi_overlay.rs` (test quét toàn bộ script). Lát này thẩm định, sửa nốt phần hỏng/thiếu, chạy test/gate rồi commit.
- **Thẩm định phần dở**:
  - `overlay.tsv`: 221 dòng thêm đều đúng dạng `khóa<TAB>bản dịch`, không trùng khóa, không có khóa định danh/callback thuần; mọi khóa literal hiển thị nguyên văn trong 49 file đích sau khi giải GB18030/UTF-8-BOM (kiểm bằng Python), **trừ 4 khóa tên vật phẩm phần thưởng** `草鞋`/`绣鞋`/`布巾`/`铜盔` lấy từ catalog `data/server/settings/item/*.txt` (không nằm trong script đích; `vi_overlay.rs` đã quét thêm thư mục item), 31 khóa option giữ đúng callback sau `/`, các cặp `<color=Red>…<color>` giữ nguyên trong cả khóa và bản dịch, bản dịch không còn ký tự Hán. Sửa một cụm dịch chưa thoát ý (`寡不敌众`: `Thiên Vương thế cô không địch nổi quân đông`).
  - `lua_vm.rs`: thay đổi dở là cập nhật khẳng định test `tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10` sang tên kỹ năng tiếng Việt (`Đường Môn`/`Phích Lịch Đạn`) — **cần thiết** vì overlay mới dịch `Msg2Player` tên kỹ năng; giữ. Chạy lại test phát hiện thêm 2 khẳng định cũ ở nhánh lv20 (`夺魂镖`, `心眼`) cũng cần đổi sang `Đoạt Hồn Tiêu`, `Tâm Nhãn`; đã sửa cùng file. Không sửa code production.
  - `vi_overlay.rs`: thay đổi dở đổi test `real_overlay_and_keys_in_repository_scripts` từ danh sách 5 script cố định sang quét toàn bộ `.lua` — **cần thiết** vì khóa mới nằm ở script Ba Lăng ngoài 5 file cũ; giữ và mở rộng quét thêm `data/server/settings/item/*.txt` để xác nhận 4 khóa tên vật phẩm phần thưởng lấy từ catalog (`草鞋`/`绣鞋`/`布巾`/`铜盔`). Không sửa code production.
  - `listen.rs`: phần test dở biên dịch lại sạch (không còn lỗi closure ở lần build hiện tại); thêm chú thích lý do cho các ngoại lệ và thêm assert 13 khóa tên vật phẩm phần thưởng đều dịch được qua `vi.translate`.
  - `tests/protocol_persistence.rs`: sửa 2 kỳ vọng bị ảnh hưởng bởi overlay mới (`坐船` → `Đi thuyền`, `巴陵县[400两]` → `Ba Lăng huyện[400两]`) để gate xanh; chỉ là kỳ vọng hiển thị, không đổi logic test.
- **File script đã bao phủ (48 file trong thư mục Ba Lăng + `Global/Station.lua` = 49 file đích)**: `data/server/script/两湖区/巴陵县/npc/` (29 file: 唐门弟子, 天忍教徒, 天王帮众, 峨嵋弟子, 杂货店老板, 武当弟子, 药店老板, 酒店老板, 铁匠, 长江码头船夫, 驿站车夫, 鱼虾摊, 洞庭湖码头船夫1/2, 路人1..10, 木人, 木桩, 武师, 沙袋, tw_ontime), `Obj/` (10 file: 储物箱1, 告示牌1, 石碑1..4, 路标1..3, 玉佩), `trap/` (9 file: 东/北/南/西门, to南岳镇, to新手客栈, to武陵山, to清溪洞, to神农架), và `Global/Station.lua`.
- **Số mục overlay**: HEAD `46` mục → phần dở worker trước `267` mục (+221) → sau bổ sung của lát này `280` mục (+13 khóa ngắn tên vật phẩm: 草鞋/绣鞋/布巾/铜盔/枇杷丸/蓬莱春/紫烟玉佩/莲子/耳环/字画/灵芝/玄参/何首乌). Không trùng khóa, không dòng TSV lỗi.
- **Số chuỗi hiển thị trong file đích** (quét tạm ngoài repo: literal đầu của `Say`/`Talk`, nhãn option, chuỗi hiển thị viết thẳng trong `Station.lua`, giải GB18030/UTF-8-BOM):
  - Tổng `236` chuỗi hiển thị duy nhất (gồm 167 mảnh literal `Say`, 38 option, 26 trang `Talk`, 3 chuỗi `Msg2Player` Station, 2 literal lựa chọn Station.lua); nếu chỉ tính literal đầu Say/Talk + option + Msg Station là `234`.
  - Trước (overlay HEAD 46 mục): phủ `37/236`, còn thiếu `199`.
  - Sau (overlay 280 mục): phủ `235/236` (và `234/234` theo tập scanner Say/Talk/option/Msg Station), còn **1** mảnh `两]` trong `Station.lua` (đơn vị giá của nhãn điểm dừng/bến động) — giữ có chủ đích, xem ngoại lệ dưới.
- **Test giao thức chứng minh không còn Hán** (`listen::tests::baling_main_route_dialogs_have_no_han_over_protocol`): dùng NPC thật Ba Lăng qua `talk`/`choose`, kiểm mọi dòng `dlg_text`/`dlg_opt`/`msg` không chứa U+4E00–U+9FFF cho: chuỗi 武师 học Khinh Công (210), hội thoại đủ 10 phe phái của Đường Môn thị vệ/Thiên Vương/Thiên Nhẫn/Nga Mi/Võ Đang, nhập phái lv10 của 5 môn phái (Đường Môn nhận `Học được kỹ năng Đường Môn` + `Phích Lịch Đạn`), thợ rèn (giao dịch), xa phu (chặn lv<10, menu 5 mục, chọn môn phái, waypoint, hết tiền), chuỗi 小渔 nhận `Tỳ Bà Hoàn` → đổi thưởng `草鞋` (task 46), chuỗi 阿芳 mua `耳环` → nhận `布巾` (task 48), và `baling_town_gate_trap_message_is_vietnamese_over_protocol` cho trap cổng Nam Nhạc. Bổ sung `listen::tests::baling_script_display_literals_all_translate_without_han` quét mọi literal Hán trong 49 file đích (`checked > 230`, không rò), gồm kiểm 13 khóa vật phẩm ngắn.
- **Ngoại lệ tường minh trong test (tối thiểu)**:
  1. `place_menu`: bỏ qua dòng `dlg_opt` chứa `[` và kết thúc `两]` — nhãn điểm dừng/bến do `Station.lua` ghép tên động từ bảng travel + mã `两]`, không phải literal tĩnh của hội thoại; `两]` chưa dịch để không phá kỳ vọng giá hiện hữu.
  2. `boots`/`helm`: bỏ qua đúng dòng `msg Bạn nhận được [草鞋].` và `msg Bạn nhận được [布巾].` — `cb_add_item` in thẳng tên vật phẩm từ item catalog, chưa đi qua overlay (khóa ngắn đã thêm sẵn nhưng không sửa code engine trong lát này; nhánh nam của test chỉ gặp 2 tên này; nữ là `绣鞋`/`铜盔` đã có khóa).
- **Test đã chạy**:
  - `cargo test -p gameserver baling_`: 15 unit + 2 protocol_persistence lọc theo tên đều pass.
  - `cargo test -p gameserver`: `115 passed` unit + `10 passed` protocol_persistence, 0 fail.
  - Gate `~/harness/gates/verify.sh .`: chạy ở bước riêng sau khi hoàn tất, PASS trước khi commit.
- **Giới hạn còn lại**: `两]` trong nhãn giá Station.lua và tên vật phẩm catalog trong `cb_add_item` (4 tên) chưa đi qua overlay ở runtime; ngoài phạm vi script ngoài tuyến Ba Lăng. Không sửa script gốc, không sửa code production engine.

## M2.5-seed2-fix — sửa hai đường bypass overlay (cb_add_item, Get*Name) + thu hẹp test

- **Điểm sửa `cb_add_item`** (`bins/gameserver/src/lua_vm.rs:1092-1125`, push tại `:1119` và `:1125`): dịch câu đã format qua `ctx.tables.vi.translate` tại đúng điểm push message cho cả nhánh nhận đồ (`Bạn nhận được [<tên>].`) và nhánh túi đầy (`Hành trang đã đầy, không nhận được [<tên>].`). Khóa ngắn tên vật phẩm trong `data/vi/overlay.tsv` vì thế có tác dụng runtime cho cả 4 tên catalog (`草鞋`→`Giày cỏ`, `绣鞋`→`Giày thêu`, `布巾`→`Khăn vải`, `铜盔`→`Đồng khôi`; sửa bản dịch `铜盔` từ `Mũ đồng` sang `Đồng khôi` theo kỳ vọng test). Các điểm push tự sinh khác trong `lua_vm.rs` giữ nguyên ngoài phạm vi.
- **Điểm sửa `Get*Name`** (`bins/gameserver/src/lua_vm.rs:950,999,1053`): `cb_get_station_name`, `cb_get_way_point_name`, `cb_get_wharf_name` dịch tên trả về Lua qua `ctx.tables.vi.translate` trước khi `push_str`, nên mọi script dựng nhãn động (`Station.lua` `StationFun`/`WharfFun`/`WayPointFun`, `SelStation`/`SelWharf` msg sau khi chọn trạm/bến) nhận tên đã dịch. Không đổi tên bảng gốc dùng tra giá (`TravelTables` vẫn giữ tên Hán nội bộ).
- **Overlay mới thêm: `+26` mục** (`280` → `306` mục, không trùng khóa):
  - Toàn bộ 15 tên `Station.txt` (14 khóa mới + cập nhật `巴陵县` → `Ba Lăng Huyện`; cập nhật luôn 3 khóa ghép `巴陵县<——>…` cùng dạng): `凤翔府`→`Phượng Tường Phủ`, `成都府`→`Thành Đô Phủ`, `大理府`→`Đại Lý Phủ`, `汴京府`→`Biện Kinh Phủ`, `襄阳府`→`Tương Dương Phủ`, `扬州府`→`Dương Châu Phủ`, `临安府`→`Lâm An Phủ`, `江津村`→`Giang Tân Thôn`, `龙门镇`→`Long Môn Trấn`, `南岳镇`→`Nam Nhạc Trấn`, `龙泉村`→`Long Tuyền Thôn`, `稻香村`→`Đạo Hương Thôn`, `永乐镇`→`Vĩnh Lạc Trấn`, `朱仙镇`→`Chu Tiên Trấn`, `巴陵县`→`Ba Lăng Huyện`.
  - Toàn bộ 8 tên `Wharf.txt` (6 tên trùng bảng trạm ở trên + 2 khóa mới): `天王帮`→`Thiên Vương Bang`, `青螺岛`→`Thanh Loa Đảo`.
  - 6 tên waypoint duy nhất thuộc các map tier 1 đã nạp `{53, 25, 70, 71, 73}` lọc theo điểm `point` trong `WayPoint.txt` (19 dòng: map 70 có 11, map 71 có 4, map 73 có 4; map 53/25 không có dòng waypoint): `武陵山脚`→`Vũ Lăng Sơn Cước`, `白水洞洞口`→`Bạch Thủy Động Khẩu`, `白水洞内洞洞口`→`Bạch Thủy Động Nội Động Khẩu`, `伏流洞洞口`→`Phục Lưu Động Khẩu`, `伏流洞内洞洞口`→`Phục Lưu Động Nội Động Khẩu`, `大酋洞洞口`→`Đại Tù Động Khẩu`.
  - Hậu tố giá `两]`→`lượng]` (chỉ khớp khi đứng trước `]`); 3 tên fallback của `TravelTables` (`无名城`→`Vô Danh Thành`, `未知码头`→`Bến Không Rõ`, `未记录`→`Chưa Ghi Nhận`) để id lạ cũng không lộ Hán.
  - Nguồn kiểm khóa ở `vi_overlay::tests::real_overlay_and_keys_in_repository_scripts` mở rộng thêm `data/server/settings/Station.txt`, `Wharf.txt`, `WayPoint.txt` và `bins/gameserver/src/travel_tables.rs` (cho 3 fallback).
- **Thu hẹp test**:
  - `listen::tests::baling_main_route_dialogs_have_no_han_over_protocol`: bỏ hẳn ngoại lệ `place_menu`, `boots`, `helm`; thêm vòng nam/nữ cho chuỗi 小渔 (`[Giày cỏ]`/`[Giày thêu]`) và 阿芳 (`[Khăn vải]`/`[Đồng khôi]`), kiểm thêm nhánh túi đầy (`Hành trang đã đầy, không nhận được [Giày thêu].` và `[Khăn vải].`), kiểm msg sau khi chọn trạm `Ngồi vững nhé! Chúng ta lên đường thôi!Nam Nhạc Trấn`, và bỏ skip `两]/SelWharf`/`两]/SelStation` trong test quét literal (suffix giờ dịch được).
  - `tests/protocol_persistence.rs` (`chengdu_driver_pays_100_to_jiangjin_then_ferry_reaches_baling_over_real_npcs`): cập nhật kỳ vọng giá `[100lượng]`/`[400lượng]`/`[800lượng]`, thêm bao phủ thuyền phu Giang Tân thật ở world 20: khẳng định mọi dòng `dlg_opt`/`dlg_text`/`msg` của menu bến (`WharfFun` qua `Station.lua`) không Hán, và khẳng định menu có `Tương Dương Phủ[400lượng]`, `Ba Lăng Huyện[400lượng]`, `Dương Châu Phủ[800lượng]`. Lời chào của thuyền phu Giang Tân nằm trong script `西南北区/江津村/职能npc/西南北区--江津村-码头船夫对话.lua` ngoài 48 file trong thư mục Ba Lăng (+ `Global/Station.lua` = 49 file đích) của seed2 nên giữ nguyên Hán; test liệt kê **1 ngoại lệ tường minh duy nhất**: `dlg_text 船夫：要坐船去哪儿呀？`.
  - Cập nhật kỳ vọng hiển thị cũ ở `listen.rs` (menu trạm Ba Lăng `Nam Nhạc Trấn[100lượng]`/`Long Tuyền Thôn[300lượng]`, menu trạm Giang Tân `Thành Đô Phủ[100lượng]`) và các unit test `lua_vm.rs` bị ảnh hưởng (`baling_newbie_task_46_xiaoyu_grants_real_boots` kiểm msg đã dịch, `add_item_dispatches_by_first_argument_type` kiểm cả nhánh thường và túi đầy đã dịch, station/waypoint/wharf labels).
- **Ngoại lệ còn lại**: không có ở test tuyến Ba Lăng (`baling_main_route_dialogs_have_no_han_over_protocol` dùng `strict` toàn bộ). Ở test thuyền phu Giang Tân (protocol_persistence) chỉ còn đúng một ngoại lệ nêu trên (lời chào script ngoài phạm vi Ba Lăng); menu bến không ngoại lệ.
- **Test đã chạy**: `cargo test -p gameserver` → `115 passed` unit + `10 passed` protocol_persistence, 0 fail. Gate `~/harness/gates/verify.sh .` chạy bước riêng, PASS trước khi commit.

## M2.5-seed2-fix2 — đóng nốt Hán tuyến về Ba Lăng ở thuyền phu Giang Tân

- **Script bao phủ thêm**: `data/server/script/西南北区/江津村/职能npc/西南北区--江津村-码头船夫对话.lua` (GB18030): toàn bộ literal đầu của 3 câu `Say` và 2 nhãn option đã đi qua overlay.
- **Overlay mới thêm: `+2` mục** (`306` → `308` mục, không trùng khóa):
  - `船夫：要坐船去哪儿呀？` → `Phu thuyền: Muốn đi thuyền đến đâu vậy?`
  - `船夫：没银子可哪里也去不了！` → `Phu thuyền: Không có bạc thì chẳng đi đâu được!`
  - Hai nhãn option `坐船/WharfFun` (`Đi thuyền/WharfFun`) và `不坐/OnCancel` (`Không đi/OnCancel`) đã có sẵn; câu nhánh lv<10 `船夫：对不起，没到十级的新手不能坐船出村。` đã có sẵn bản dịch `Thuyền phu: Xin lỗi, tân thủ chưa đến cấp 10 không được đi thuyền rời thôn.`.
- **Test**: `tests/protocol_persistence.rs::chengdu_driver_pays_100_to_jiangjin_then_ferry_reaches_baling_over_real_npcs` bỏ ngoại lệ lời chào, khẳng định đúng `dlg_text Phu thuyền: Muốn đi thuyền đến đâu vậy?`; thêm nhánh `Không đi` (callback `OnCancel`) khẳng định `dlg_text Phu thuyền: Không có bạc thì chẳng đi đâu được!`; mọi dòng `dlg_text`/`dlg_opt`/`msg` của lời chào, nhánh hủy và menu bến đều assert không có Hán U+4E00–U+9FFF. Nhánh `GetLevel() < 10` chưa test qua giao thức trong file này (nhân vật test đặt `level=10`); khóa dịch của câu đó đã có sẵn trong overlay từ trước.
- **Ngoại lệ lời chào đã đóng**: không còn ngoại lệ Hán nào ở thuyền phu Giang Tân trong test giao thức.
- **Test đã chạy**: `cargo test -p gameserver chengdu_driver_pays_100_to_jiangjin_then_ferry_reaches_baling_over_real_npcs`; gate `~/harness/gates/verify.sh .` chạy bước riêng, PASS trước khi commit.

## M7-tier1 — playtest một lệnh, chốt tài liệu và đóng băng tier 1

### Sản phẩm

- `scripts/playtest/smoke.py` (Python stdlib, TCP thật): nhận `host port [data-root]`; tạo tài khoản/nhân vật ngẫu nhiên mỗi lần chạy; in mốc `PASS a`…`PASS i` và `PASS summary`; bước nào fail in `FAIL <bước>: <lý do>` kèm các dòng phản hồi server liên quan và thoát mã 1. Không dùng thư viện ngoài stdlib.
- `scripts/playtest/run.sh`: từ gốc repo chạy `cargo build -p gameserver`, tạo DB tạm trong `mktemp -d` (dọn khi xong), bật `JX_DEV=1` + `JX_DB_PATH` **chỉ** cho tiến trình server cổng 0, đọc cổng thật từ dòng `listening 0.0.0.0:<port>` trên stdout, chạy `smoke.py`, tắt server, trả mã thoát của smoke. Không tạo file DB/log/ảnh trong repo.
- Không sửa code engine/client, không sửa script gốc; không cần thêm khóa `data/vi/overlay.tsv` (các thoại trên tuyến đã có khóa từ M2.5-seed2/seed2-fix/seed2-fix2).

### Cách suy ô trap bước f (từ dữ liệu thật trong repo)

- Đọc `bins/gameserver/src/region.rs`: `section(bytes, index)` = bảng đầu file `u32 count`, mỗi mục 8 byte `(offset, length)` tính từ sau bảng; `collect_traps_in_region` đọc section 1: `u32 count` + `count × 8` byte, mỗi mục `(cx: u8, cy: u8, num_cell: u8, pad, tid: u32 LE)`; ô trap là `gx = rx*16 + cx + j`, `gy = ry*32 + cy`, với `rx, ry` lấy từ tên `v_<ry>/<rx>_Region_S.dat`. `listen.rs::index_trap_scripts` map `tid = jx_pak::file_name_to_id(gbk(vpath))` → script; `file_name_to_id` được chép đúng vào `smoke.py` (kể cả byte GBK ≥ 128 xử lý có dấu như C++ Win32).
- `smoke.py` tính id cho `\script\西南北区\唐门\唐门\Trap\唐门to成都.lua` = `0x64a27863`, quét 845 file `Region_S.dat` của world 25 (map dir lấy từ `data/server/settings/MapList.ini`, GBK) → đúng 54 ô trap (trong đó 49 ô đi được), trải `(3518,5767)..(3528,5755)`. Đường đi từ spawn Đường Môn `(127424,167520)` dùng BFS trên grid chướng ngại của `Region_S` (section 0, `cell = x*32+y`, nibble thấp ≠ 0 là chặn), chỉ cho phép đi qua trap cổng có script chứa `SetFightState`+`SetPos` (ví dụ `唐门南门.lua`) và trap đích; khi chạm trap cổng, server trả `warp 25 <SetPos*32>` nên `smoke.py` đọc lại vị trí thật từ dòng `ok move`/`warp` rồi tính lại đường. Kết quả: chạm trap đích → `warp 11 103168 173856` (3224*32, 5433*32), khớp yêu cầu.

### Kết quả playtest hai lần liên tiếp (DB tạm mới mỗi lần)

- Lệnh: `bash scripts/playtest/run.sh` (lần 1 và lần 2 chạy liên tiếp trước commit, `cargo build -p gameserver` xong trong ~0.2–0.5s).
- Lần 1: `PASS a` (world 53, series 1, level 1, pos 50432,100864) → `PASS b.1..b.3` (梅花鹿 lv1 ×2: exp 0→45→90; 白猪 lv4 gain 60: level 1→2, exp 90→50) → `PASS c` (addexp từng cấp tới level=10, cash=500) → `PASS d` (warp 25 127424 167520, skills [1,2,43,44,45,46,53], không có 47/48) → `PASS e` (quit/login/selectchar giữ world 25, faction 唐门, cùng tập skills) → `PASS f0` (tid 0x64a27863, 54 ô) / `PASS f` (warp 11 103168 173856) → `PASS g` (Thành Đô → Giang Tân warp 20 110400 195392, cash 500→400) → `PASS h` (Giang Tân → Ba Lăng warp 53 57696 100736, cash 400→0) → `PASS i` (梅花鹿 lv1 gain 27, exp 0→27) → `PASS summary: steps a b c d e f g h i all PASS`.
- Lần 2: toàn bộ a–i PASS; lần này thuyền về bến còn lại `warp 53 48608 92608`, cash vẫn 500→400→0; các mốc khác giống lần 1 (b 3 kill: 梅花鹿, 梅花鹿, 白猪).
- Bằng chứng cho bước f và cộng đồng: `smoke.py` chỉ đọc file trong repo, không ghi DB thật, không dùng `addexp` trong bước b (chỉ dùng từ bước c theo yêu cầu), không dùng `SetPos`/SQL để nhảy bước.

### Đối chiếu nghiệm thu M0–M6 (theo bản giao việc 1–20) ↔ bằng chứng

| Mốc | Nghiệm thu trong bản giao việc | Bằng chứng đã đóng | Trạng thái |
|---|---|---|---|
| M0. Nền | test + server/client + ảnh mốc; tạo `BAO_CAO.md` | commit `836762e4`, `BAO_CAO.md` mục M0, `out/shots/m0-baseline.png` (local, gitignore) | PASS |
| M1. Khóa dev + sửa tài liệu | test cả hai trạng thái cờ; thiếu cờ `addexp`/`openshop` trả `fail`; `Sale` NPC bán bình thường; sửa 3 chỗ HANDOFF | `6f4839b2`; test `dev_commands_rejected_without_jx_dev`, `dev_enabled_requires_exactly_one`, `buy_sell_not_gated_by_jx_dev_flag`, `baling_smith_sale_via_real_npc_talk_without_jx_dev`; HANDOFF 861/53, CI macOS, 21.836 file tracked | PASS |
| M2. Tân thủ + Đường Môn + nền Việt hoá | nhân vật mới hệ Mộc → vào phái → học/dùng chiêu tới lv20; vá AddItem/ReturnFromPortal/world 25; nền overlay + áp dụng Ba Lăng/Đường Môn | `74194758` (world 25), `a6997801`/`3a0bc8b6` (AddItem số + gửi túi), `cecbddfb` (chiêu 43–46 lv10, 47–48 lv20), `62a232cf`/`281f2822` (ReturnFromPortal + schema v5), `da4ea7b2`/`beff8615` (overlay foundation + wiring), `1b93b911`/`41f562c2`/`3f272b2d` (Việt hoá Ba Lăng, Giang Tân); test `tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10`, `tangmen_disciple_learns_all_skills_over_protocol_and_can_attack_with_them`, `faction_survives_logout_and_restart`; ảnh local `out/shots/m2-tangmen.png`, `m2-tangmen-mapname.png`, `m2-skill45-effect.png`, `m2-skill47-effect.png`; playtest mốc d/e (lv10, chưa có 47/48; học 47/48 ở lv20 bằng test giao thức) | PASS (chiêu dùng thật 45/47 kiểm bằng test + ảnh; playtest mới dừng lv10) |
| M3. Đánh quái luyện cấp | kịch bản giết quái thật lên cấp + nhặt đồ + trang bị + stat; ít nhất một lần lên cấp từ combat; có ước tính thời gian 1→20; hồi sinh theo `RevivePos` | `abc0320a`/`981d8970`/`72ccc265` (test `leveling_loop_kill_loot_equip_stats_and_relog`, oracle EXP theo `NpcS.txt`/`standard.lua`, biên vital sau relog), `fd14d16a` (hồi sinh `rev_pos`), `m2-tangmen`; playtest mốc b (3 kill thật lên level 2, EXP tăng từng kill 0→45→90→50) và i (lv10 giết hươu +27 exp); test local first kill 梅花鹿 lv1 exp 45, 草鞋 def 8→15 (armor delta 7) | PASS trừ **thiếu ước tính thời gian cấp 1→20** (khoảng trống ghi nhận) |
| M4. Đi lại (xa phu/bến/waypoint) | khứ hồi Ba Lăng ↔ Đường Môn và Ba Lăng ↔ một thành; trừ đúng tiền; thiếu tiền từ chối | `36a2ebfb`/`d31de9a8` (loader 6 bảng + chiều giá), `47c49243`/`c667f835` (Station/Wharf/WayPoint + PrePay + trạm đã đi), `1506556a` (world 11), `5ef955fc` (xa phu Thành Đô), `281f2822` (town-portal một lần); test `chengdu_driver_pays_100_to_jiangjin_then_ferry_reaches_baling_over_real_npcs`, `chengdu_driver_without_100_cash_neither_charges_nor_warps`, `baling_driver_trip_over_protocol_pays_once_records_stations_and_rolls_back_on_save_failure`, `jiangjin_driver_takes_the_player_to_chengdu_over_protocol`, `town_portal_menu_returns_to_the_stored_point_once_and_never_again_over_protocol`; playtest mốc f/g/h khép vòng Đường Môn→Thành Đô→Giang Tân→Ba Lăng, trừ đúng 100 rồi 400 lượng | PASS (còn thiếu script xa phu các thành khác và đường ghi `return_pos`/土地符) |
| M5. Mission + hẹn giờ | một mission và một hẹn giờ chạy hết vòng; trạng thái còn đúng sau relog | `eca4f85c` (SetTimer/StopTimer/GetRestTime, `TimerTask.txt` → `OnTimer`, tasks 220/221, tick + relog); **M5.2** API mission cấp world (`GetMissionV`/`SetMissionV`/`StartMissionTimer`/`StopMissionTimer`/`CloseMission`/`GetMSRestTime`/`Msg2MSAll`/`GetNextPlayer`/`GameOver`/`AddNpc`/`RevivalAllNpc` + `GetMSPlayerCount`/`PutMessage`/`GetName`/`SetLogoutRV`), state World không persist; test `mission_values_are_world_level_per_mission_id_and_separate_from_tasks`, `mission_timers_next_player_close_and_game_over_are_isolated`, `real_songjin_mission_scripts_run_without_lua_failures`, `mission_timer_tick_rearms_to_players_in_same_world_and_stops`, `add_npc_and_revival_all_npc_update_the_world_npc_list` | PASS API mission (gameplay chiến trường/map chờ tier sau) |
| M6. Quét Việt hoá | công cụ quét đếm số chuỗi Hán = 0; liệt kê chuỗi không dịch được; sửa tên bản đồ bị minimap che | `1b93b911`/`41f562c2`/`3f272b2d` + `beff8615` (overlay 308 mục, string_ids 8 mục, test không Hán tuyến Ba Lăng/Giang Tân), `e742abe5` (minimap title), test `baling_main_route_dialogs_have_no_han_over_protocol`, `baling_script_display_literals_all_translate_without_han`, `real_overlay_and_keys_in_repository_scripts`, `display_map_name_covers_loaded_tier1_maps`; ảnh local `out/shots/m6-minimap-title*.png` | PARTIAL (lịch sử M6) — mới phủ tuyến chính (48 script trong thư mục Ba Lăng + `Global/Station.lua` = 49 file đích, cùng Giang Tân/Thành Đô trên tuyến); quét toàn bộ 861 script chưa đạt 0 chữ Hán. **Cập nhật M-vi-cities/M-vi-rest:** overlay **901 mục**; 25/25 world CITIES (463 talker + 31 helper Include) và toàn bộ 39 world nạp được có talker (517 distinct/510 hiện có + 22 helper Include) đã phủ 0 chuỗi Hán hiển thị; còn 7 script chưa port (tên NPC/quái hiển thị đã phủ ở M-vi-npcnames; tên hiển thị vật phẩm đã phủ ở M-vi-itemnames: `item_names.tsv` 783 mục/827 template) |
| M7. Chốt | chạy lại kịch bản từ DB trống, ảnh, cập nhật HANDOFF/BAO_CAO | lát này: `scripts/playtest/run.sh` + `smoke.py` PASS 2 lần liên tiếp DB trống/tạm; `HANDOFF.md` cập nhật số liệu/env/hệ/tình trạng tier 1; mục này trong `BAO_CAO.md` | PASS theo phạm vi tier 1 đã đóng băng dưới đây |

### Khoảng trống còn lại đã biết (tier 1)

1. **Obj tương tác chưa có**: chưa có lệnh giao thức chạy script obj, nên hai portal obj Đường Môn (`西南北区-唐门-传送门1/2.lua`) chưa kích hoạt thật trong game dù `ReturnFromPortal()` đã đúng ngữ nghĩa town-portal một lần và đã lưu điểm qua relog; chưa có đường dùng 土地符 nên `return_pos` luôn 0.
2. **Mission API chưa có**: `GetMissionV`/`SetMissionV`/`StartMissionTimer`/`StopMissionTimer`/`CloseMission`/`GetMSRestTime`/`Msg2MSAll`/`GetNextPlayer`/`GameOver`/`AddNpc`/`RevivalAllNpc` chưa cài; mới có hẹn giờ nhân vật `SetTimer/StopTimer/GetRestTime`.
3. **Chiến đấu/trang bị**: chưa kiểm `EqtLimit` (47 yêu cầu vũ khí phi tiêu), chưa có DoT (`poisondamage_v`) / buff `add*damage_v` / bẫy `physicsdamage_v` của 46, chưa có bảng kháng hệ của quái (damage hệ cộng thẳng); `AttackRadius/TimePerCast` cooldown server chưa kiểm.
4. **Việt hoá**: overlay mới phủ tuyến chính (308 mục), chưa quét hết 861 script; tên NPC trong `msg` combat lấy từ `NpcS.txt` chưa dịch; còn đúng các ngoại lệ đã ghi ở các mục M2.5 trước. **(Cập nhật M-vi-cities/M-vi-rest: overlay 901 mục; 25/25 world CITIES + toàn bộ 39 world nạp được có talker + helper Include phủ 0 chuỗi Hán hiển thị; còn 7 script chưa port; tên NPC/quái hiển thị đã phủ ở M-vi-npcnames; tên hiển thị vật phẩm đã phủ ở M-vi-itemnames qua `item_names.tsv` 783 mục/827 template, 0 Hán, còn định danh item/HaveItem giữ Hán có chủ ý.)**
5. **Đi lại**: danh sách trạm bị cắt 6 mục theo `Station.lua`; chưa có script xa phu các thành ngoài Giang Tân/Thành Đô; `WayPointPrice`/`GetPrice2WayPoint`, `SetLogoutRV` chưa cài.
6. **M3**: chưa có số đo/ước tính thời gian chơi cấp 1→20; drop pool lọc theo level chứ chưa lọc `req_sex`/`req_level` (có thể rơi đồ nữ/req cao).

### Tuyên bố đóng băng tier 1

Playtest một lệnh từ DB trống/tạm đã PASS toàn bộ a–i hai lần liên tiếp và gate `~/harness/gates/verify.sh .` PASS tại bước riêng trước commit. **Đóng băng tier 1 (cấp 1–20, tuyến Ba Lăng → Đường Môn → Thành Đô → Giang Tân → Ba Lăng) tại commit của lát M7-playtest trên nhánh `dev` (commit ngay sau `3f272b2d`)**; các khoảng trống trên là backlog ngoài phạm vi đóng băng, không chặn tuyến chính.

## M7-fix — sửa lỗi gate/verifier sau lát M7-playtest

- `scripts/playtest/smoke.py` (BFS `travel`, khoảng dòng 350-356): khi `best == idx` (không nới được bước dài hơn một ô), không ép `best = idx+1` bỏ qua kiểm tra cấm nữa; kiểm `line_hits_forbidden(pos, wm.center(path[idx+1]), allowed_base)` cho bước một ô kế tiếp, nếu bị chặn thì `fail` thay vì gửi move xuyên trap cấm.
- `scripts/playtest/smoke.py` (bước i, khoảng dòng 748-753): đọc lại `world, pos` từ `travel(...)`, assert `world == 53` và `pos` quanh `HUNTING_GROUND` (bán kính 300) trước `approach_and_kill`, tránh PASS giả nếu có warp cross-world bất ngờ.
- `HANDOFF.md`: sửa số liệu cây hiện tại thành 864 script Lua (861 gốc + 3 thêm ở các lát portal/xa phu) ở mục cấu trúc và mục 7.1; làm rõ world `47 slot listed, 43 slot có .wor / 41 map nạp được thực tế (world 100/101 thiếu thư mục region nên no playable spawn)` theo boot thật (`worlds 47 listed, 43 loaded`, `loaded 41 maps`, `lua files 864`).
- `BAO_CAO.md`: sửa số `.lua` ở M1 thành 864 (861 gốc + 3 thêm); làm rõ phạm vi Ba Lăng ở M2.5-seed2/M6 là 48 file trong thư mục `data/server/script/两湖区/巴陵县` + `Global/Station.lua` = 49 file đích (không phải 49 script trong thư mục Ba Lăng).
- Kiểm chứng: `bash scripts/playtest/run.sh` PASS toàn bộ a-i với `smoke.py` mới; gate `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit.


## T2-1 — Nhập môn ở Ba Lăng cho các phái còn lại (Nga Mi, Võ Đang, Thiên Nhẫn, Thiên Vương)

### Kiểm kê

Trước lát T2-1fix, `data/server/script/两湖区/巴陵县/npc` trong repo có **5** script gọi trực tiếp `SetFaction` (kiểm bằng grep): 唐门 (đã đóng băng ở tier 1) và 4 phái dưới đây. Bản server1 cùng thư mục có **10** script tuyển đệ tử: 5 file gốc tương ứng (dùng cho đối chiếu) cộng 5 file `巴陵_职能_*.lua` (少林罗汉, 五毒散人, 翠烟花使, 昆仑护法, 丐帮弟子) `Include` mẫu `global/各派接引弟子/<phái>接引弟子.lua` cho 5 phái còn lại (少林派, 五毒教, 翠烟门, 昆仑派, 丐帮); nay 5 NPC đó đã có script trong repo, viết lại theo mẫu 5 script repo ở mục **T2-1fix** bên dưới (không chép template server1). Phần bảng/test của mục T2-1 này chỉ nói về 4 phái đầu.

Quy tắc chọn tập chiêu kỳ vọng: **đúng những `AddMagic` mà `go()` của script chạy** (script là nguồn sự thật; không thêm cho giống mẫu Đường Môn, vì Đường Môn là script đã được vá riêng ở M2.4). `Skills.txt` chỉ dùng để đối chiếu: test đọc `\settings\Skills.txt` thật, kiểm mỗi id kỳ vọng có tên Hán đúng và `ReqLevel` đúng như bảng. Series theo `settings/faction/门派设定.ini` khớp điều kiện script (金0 天王, 水2 Nga Mi, 火3 Thiên Nhẫn, 土4 Võ Đang); `SetCamp` khớp cột Camp (正派1, 邪派2, 中立3).

| Phái (NPC, script) | Điều kiện nhập môn trong script | Chiêu học khi `go()` | Đích warp `NewWorld` / rev | Kết quả |
|---|---|---|---|---|
| 峨嵋派 Nga Mi (`巴陵县_峨嵋弟子对话.lua`, 峨嵋锦衣尼) | `GetSeries()==2` (Thủy); `GetLevel()>=10`; **nữ** (`GetSex()==0` bị từ chối “本门只收女弟子”); chưa có phái; `GetTask(1)==0` | 80 飘雪穿云 (Req 10). Không học 77/79/81 (Req 10 trong `Skills.txt`) — script không dạy | world 13 `(1898,4978)`, rev `(13,13)`; **world 13 không nằm trong 47 world boot liệt kê, chưa nạp** | ĐẠT (warped=None, phái/chiêu đã ghi; map chưa nạp) |
| 武当派 Võ Đang (`巴陵县_武当弟子对话.lua`, 武当道人) | `GetSeries()==4` (Thổ); `GetLevel()>=10`; **không có điều kiện giới tính**; `GetTask(5)==0` | 153 怒雷指 (Req 10) | world 81 `(1574,3224)`, rev `(81,40)`; **world 81 đã nạp** (boot: `world 81 … 武当派`) | ĐẠT (warp thật khi world có trong tập nạp) |
| 天忍教 Thiên Nhẫn (`巴陵县_天忍教徒对话.lua`, 天忍死士) | `GetSeries()==3` (Hỏa); `GetLevel()>=10`; **không có điều kiện giới tính**; `GetTask(4)==0` | 135 残阳如血 (Req 10) | world 49 `(1644,3215)`, rev `(49,28)`; **world 49 không nằm trong 47 world boot liệt kê, chưa nạp** | ĐẠT (warped=None, phái/chiêu đã ghi; map chưa nạp) |
| 天王帮 Thiên Vương (`巴陵县_天王帮众对话.lua`, 天王将领) | `GetSeries()==0` (Kim); `GetLevel()>=10`; **nam** (`GetSex()==1` bị từ chối); `GetTask(3)==0` | 29 斩龙决, 30 回风落雁 (Req 10) và 31 行云决 (**Req 20** trong `Skills.txt`, script vẫn cho ở lv10 — giữ nguyên, ghi nhận) | world 59 `(1425,3472)`, rev `(59,21)`, `SetFightState(1)`; **world 59 đã nạp** (boot: `world 59 … 天王帮`) | ĐẠT sau vá `SetRank(43)` |

Chung cho cả bốn: `go()` đặt `SetTask(<slot>,10)`, `SetFaction(<tên Hán>)`, `SetCamp`/`SetCurCamp` (Nga Mi 1, Võ Đang 1, Thiên Nhẫn 2, Thiên Vương 3), `SetRank` (Nga Mi 13 布衣尼, Võ Đang 7 道童, Thiên Nhẫn 55 杀手, Thiên Vương 43 侍卫 — khớp `client/settings/RankSetting.txt`); chiêu học ở cấp 0 và `learn_magic` không nhân đôi khi `go` chạy lại. Thứ tự script là `NewWorld` trước rồi mới ghi phái/chiêu, nên world chưa nạp (13, 49) chỉ trả `warped=None` kèm thông báo “Bản đồ N chưa được tải”, người chơi ở lại Ba Lăng nhưng đã vào phái và có chiêu — giống Đường Môn trước M2.1. Điều kiện chỉ nằm ở hàm `yes()`; dưới cấp 10 hoặc sai hệ/giới tính chỉ hiện `Say(..., 0)` không có lựa chọn `go`.

### Vá

- **`巴陵县_天王帮众对话.lua`, `go()`**: bỏ dấu comment `--SetRank(43)` (1 dòng; bỏ đúng 2 byte `--` khỏi token 13 byte `--SetRank(43)`, file 3783→3781 byte — kiểm bằng `git show ab84fb1fb~1:` / `git show ab84fb1fb:` + `wc -c`; file giữ nguyên GB18030/CRLF). Bằng chứng lệch: server1 cùng đường dẫn (qua `global/各派接引弟子/天王接引弟子.lua`) chạy `SetRank(43)` khi nhập môn, và chính thông báo của repo là “先从一个小小的侍卫做起吧” (rank 43 = 侍卫 trong `RankSetting.txt`); nhân vật Thiên Vương trước đó vào phái với `rank=0`. Fail-trước: test ma trận `baling_faction_recruiters_matrix_gate_join_skills_and_warp` rớt ở `assert_eq!(pv.stats.rank, 43)` (`left: 0, right: 43`) trước khi sửa; pass sau khi sửa.
- Không phát hiện hàm Lua chưa cài hay lệch engine ở tầng dùng chung cho bốn phái này (không `fail lua`; `NewWorld`, `SetRevPos`, `SetFightState`, `SetCamp`, `SetCurCamp`, `SetRank`, `AddMagic`, `GetSex`, `GetSeries` đều đã có). Không sửa engine.
- Không vá và ghi nhận: Nga Mi/Võ Đang/Thiên Nhẫn chỉ học 1 chiêu khi nhập môn (script gốc), khác với Đường Môn (6 chiêu nhờ vá M2.4) và khác server1 (`add_em/add_wd/add_tr(10)` còn thêm 85, 155, 145 — id mà `Skills.txt` repo ghi Req 30/20/40 — nên không đem sang). Chiêu `Req=10` khác của mỗi phái trong `Skills.txt` (Nga Mi 77/79/81, Võ Đang 151/152/154, Thiên Nhẫn 131/132/134/136/137, Thiên Vương 23/24/26) hiện **không** được học khi nhập môn; nếu cần giống Đường Môn thì là quyết định thiết kế riêng (nới `go()` theo bảng `{id, cấp, tên}`).

### Test

- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp` (mới, ma trận 4 phái, đọc script thật + `Skills.txt` thật): với mỗi phái — tên/ReqLevel từng chiêu khớp `Skills.txt`; lv1 và lv9 đúng hệ bị chặn; mọi hệ sai (cả lv10 và lv60) bị chặn; sai giới tính bị chặn (Nga Mi nam, Thiên Vương nữ) còn Võ Đang/Thiên Nhẫn nữ vẫn được (“không có điều kiện giới tính”); chuỗi `main`→(`select`)→`yes`→`go` ở lv10 đúng hệ/giới; sau `go`: đúng tên Hán phái, task slot=10, camp/cur_camp, rank, rev_pos, fight_state, tập chiêu non-basic **đúng bằng** tập kỳ vọng (không thừa/thiếu, cấp 0), số thông báo nhập môn đúng và không còn chữ Hán; `go` lặp không nhân đôi; world chưa nạp → `warped=None`, người chơi ở world 53 + thông báo “chưa được tải”; world đích có trong tập nạp → `warped=Some((world, x*32, y*32))`; người đã thuộc phái khác (lv30) nói chuyện không nhận chiêu.
- `listen::tests::baling_main_route_dialogs_have_no_han_over_protocol` (mở rộng): qua giao thức thật, mỗi phái (kể cả Đường Môn) khẳng định thêm tập chiêu non-basic đúng (43-46 / 135 / 29,30,31 / 80 / 153).
- Hồi quy: `tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10`, `tangmen_disciple_learns_all_skills_over_protocol_and_can_attack_with_them`, `tangmen_guard_dialog_is_vietnamese_over_protocol_and_keeps_callbacks`, `baling_main_route_dialogs_have_no_han_over_protocol` (menu võ sư 10 phe phái) chạy nguyên văn, xanh.

## T2-1fix — 5 NPC tuyển đệ tử còn lại ở Ba Lăng (Thiếu Lâm, Ngũ Độc, Thúy Yên, Côn Lôn, Cái Bang)

### Quyết định thiết kế (phương án B) và bằng chứng

Template server1 `script/global/各派接引弟子/<phái>接引弟子.lua` **không port nguyên văn được vào repo**: (1) `SetFaction("shaolin"/"wudu"/"cuiyan"/"kunlun"/"gaibang")` dùng tên pinyin của server1 (`settings/faction/门派设定.ini` của server1 có `Name=shaolin`), còn repo dùng tên Hán `少林派/五毒教/翠烟门/昆仑派/丐帮` (`data/server/settings/faction/门派设定.ini`, 5 script cũ và test); (2) `go()` của template không có `AddMagic` nào mà gọi `add_sl/add_wu/add_cy/add_kl/add_gb(10)` trong `global/skills_table.lua`; (3) mỗi template `Include` 7 file không có trong repo (`newtask_head`, `knowmagic`, `skills_table`, `map_helper`, `freshman_match/head`, `cfg_server`, `thattruyen_head`) và dùng API chưa cài (`nt_getTask/nt_setTask`, `GetLastFactionNumber/SetLastFactionNumber`, `Msg2Faction`, `AddNote`, `CFG_SkillNhapMon`); `cb_include` nuốt lỗi khi thiếu file nên script sẽ chạy hỏng ngầm. Quyết định: giữ đúng tên/đường dẫn 5 file `巴陵_职能_*.lua`, viết `go()` trực tiếp theo mẫu 5 script repo với hằng lấy từ template server1 + `skills_table.lua`; không port template, không thêm Include, không sửa engine.

Nguồn hằng (chỉ đọc, `server clone/server1/script/`): `global/各派接引弟子/{少林,五毒,翠烟,昆仑,丐帮}接引弟子.lua` (`enroll_select`, `go`, `default_talk`) và `global/skills_table.lua` (`add_sl` dòng 444, `add_wu` 586, `add_cy` 742, `add_gb` 876, `add_kl` 998). Quy ước series khớp engine repo (0 Kim, 1 Mộc, 2 Thủy, 3 Hỏa, 4 Thổ — đúng như 5 script cũ: Thiên Vương 0, Đường Môn 1, Nga Mi 2, Thiên Nhẫn 3, Võ Đang 4). Template không có điều kiện giới tính ở bất kỳ phái nào (kiểm cả `enroll_select`/`go` của Thiếu Lâm).

### `add_xx(10)` — chiêu thực thi ở mốc lv10 (template gọi `add_xx(10)` khi `CFG_SkillNhapMon` bằng 0 hoặc không khớp; các nhánh 1–3 gọi `(70)`/nhiều phái là cấu hình “thể nghiệm”, không đem sang)

Trong mỗi hàm chỉ khối `if (lvl >= 10)` chạy ở lv10 (các khối `>=20/30/…/90` không chạy); mỗi khối gồm hai `AddMagic` (kèm `HaveMagic(id) == -1`):

| Phái | `add_xx(10)` | id (thứ tự trong hàm) | Skills.txt repo: tên / ReqLevel |
|---|---|---|---|
| 少林派 | `add_sl` 445-452 | 14, 10 | 14 行龙不雨 / **30**; 10 金刚伏魔 / 10 |
| 五毒教 | `add_wu` 587-594 | 63, 65 | 63 毒砂掌 / 10; 65 血手毒杀 / **20** (comment server1 ghi 血刀毒杀; thông báo Việt giữ “Huyết Đao Độc Sát” của template) |
| 翠烟门 | `add_cy` 743-750 | 99, 102 | 99 风花雪月 / 10; 102 风卷残雪 / **20** |
| 昆仑派 | `add_kl` 999-1006 | 169, 179 | 169 呼风法 / 10; 179 狂雷震地 / **40** |
| 丐帮 | `add_gb` 877-884 | 122, 119 | 122 见人伸手 / **30**; 119 沿门托钵 / **20** |

Script (như Thiên Vương 31) dạy sớm các chiêu có `ReqLevel` > 10 (14, 65, 102, 179, 122, 119); giữ đúng như template, ghi nhận.

### Bảng 5 phái (điều kiện / chiêu / warp / rank)

| Phái (NPC, file) | Điều kiện (template → script) | `go()` | Đích `NewWorld` / rev | Boot hiện tại |
|---|---|---|---|---|
| 少林派 (少林罗汉, `巴陵_职能_少林罗汉.lua`) | `GetSeries()==0`; `GetLevel()>=10` **và `HaveMagic(29)==-1`** (template chặn người đã có 斩龙决; sai thì hiện câu “căn bản còn kém”); không giới tính | `SetRevPos(103,51)`, `SetTask(7,10)`, `SetFaction("少林派")`, camp 1, rank 1, `AddMagic` 14,10, `Msg2Player`, `NewWorld` | world 103 `(1845,2983)`, rev `(103,51)` | world 103 **không** có trong `WorldSet.ini` → `warped=None` + “Bản đồ 103 chưa được tải” |
| 五毒教 (五毒散人, `巴陵_职能_五毒散人.lua`) | `GetSeries()==1`; `GetLevel()>=10`; không giới tính | `SetRevPos(183,70)`, `SetTask(10,10)`, `SetFaction("五毒教")`, camp 2, rank 49, `AddMagic` 63,65 | world 183 `(1746,2673)`, rev `(183,70)` | không nạp → `warped=None` |
| 翠烟门 (翠烟花使, `巴陵_职能_翠烟花使.lua`) | `GetSeries()==2`; `GetLevel()>=10`; không giới tính (script không chặn nam dù lore toàn nữ — như template) | `SetRevPos(154,61)`, `SetTask(6,10)`, `SetFaction("翠烟门")`, camp 3, rank 31, `AddMagic` 99,102 | world 154 `(403,1361)`, rev `(154,61)` | không nạp → `warped=None` |
| 昆仑派 (昆仑护法, `巴陵_职能_昆仑护法.lua`) | `GetSeries()==4`; `GetLevel()>=10`; không giới tính | `SetRevPos(131,57)`, `SetTask(9,10)`, `SetFaction("昆仑派")`, camp 3, rank 19, `AddMagic` 169,179 | world 131 `(1582,3175)`, rev `(131,57)` | không nạp → `warped=None` |
| 丐帮 (丐帮三袋弟子, `巴陵_职能_丐帮弟子.lua`) | `GetSeries()==3`; `GetLevel()>=10`; không giới tính | `SetRevPos(115,53)`, `SetTask(8,10)`, `SetFaction("丐帮")`, camp 1, rank 37, `AddMagic` 122,119 | world 115 `(1501,3672)`, rev `(115,53)` | không nạp → `warped=None` |

Slot task `7/10/6/9/8` = `nt_getTask(7/10/6/9/8)` của template (`UTask_sl/wu/cy/kl/gb`), ghi giá trị 10 theo mã hoá của repo (template ghi `10*256`, mã hoá `nt_*` không có trong repo; 5 script cũ cũng dùng `SetTask(slot,10)`; 0 = chưa nhập, 70 = xuất sư). Khác 4 script cũ: `NewWorld` đặt **cuối** `go()` (đúng thứ tự template) nên phái/chiêu/rank/rev ghi xong rồi mới warp; không gọi `SetFightState` (template không có; fight_state giữ 0). Luồng: `main` → (chưa nhập, `GetTask(slot)==0`) `Talk(1,"enroll_select",…)` → `enroll_select()` kiểm hệ/cấp → `Say(…,2,"加入…/go","让我再仔细想想/no")` → `go`; sai hệ hoặc chưa đủ cấp chỉ hiện `Say(…,0)` không có lựa chọn `go`. Người đã thuộc phái khác nói đúng câu xã giao của template theo 10 phái (người cùng phái chỉ nghe câu chào, không có menu về phái).

### Đã cắt khỏi template (hook/event/hoạt động, không nằm trong lõi enroll_select/go/menu)

`default_talk` kiểm `ThoiGianHetHanDiemTP`/`ThoiGianOpenStr` (khoá giờ mở máy); nhánh `Uworld1000` + `GetLastFactionNumber` (giáo dục tân thủ “Long Ngũ”); `nt_getTask(75)==255` (野球拳); nhánh xuất sư `>=70*256` (và menu nhánh cùng phái) có các nút `return_yes` (đưa về phái), `map_help`, `skill_help`, `tt_learn` (Thất Truyền) — đều bị cắt; nút thứ 3 `Uworld1000_knowmagic` cũng bị cắt nhưng thuộc hộp thoại xác nhận `enroll_select` (`Say(…, 3, "…/go", "…/no", "…/Uworld1000_knowmagic")`), không phải nhánh xuất sư; `defection_get/defection_no` (chuyển phái, cả phần comment); `*_check_yes` (phục hồi biến nhiệm vụ; chỉ lấy câu “khác hệ” làm lời từ chối sai hệ — template im lặng khi sai hệ, repo có lời từ chối rõ); `nt_setTask(1000,260)`, `nt_setTask(137,…)`, `SetLastFactionNumber`, `Msg2Faction`, `AddNote`; các nhánh `CFG_SkillNhapMon` 1–3 (`(70)` và nhiều phái). Không đưa vào: kiểm chéo quest nhập môn của phái anh em (`UTask_tw/tm/em/wd/tr` trong khoảng quest) và `GetCamp()==0` — mã hoá `*256` không có trong repo và người chưa có phái luôn camp 0; ghi nhận là khác biệt có chủ ý. Sửa lỗi gõ `Họcđược` → `Học được` ở lời chào Thúy Yên.

### Chữ hiển thị và overlay

Script mới viết bằng chữ Hán (UTF-8 BOM, CRLF, theo mẫu 5 script cũ); câu Hán do người port soạn theo nghĩa câu server1 vì server1 chỉ có bản TCVN3. Bản Việt trong `data/vi/overlay.tsv` là câu TCVN3 của template giải bằng bảng T3 của `vi_overlay.rs`/`scan.py` (chuẩn hoá khoảng trắng thừa, thêm tiền tố người nói theo thói quen overlay). Thêm **92** mục (308 → **400**): 5 NPC × (10 câu theo phái + câu giới thiệu + câu hỏi + câu thiếu cấp + câu sai hệ + câu đang làm nhiệm vụ + câu đã xuất sư + thông báo nhập môn + nhãn `加入…/go`) + trang 2 của Thúy Yên với Cái Bang + nhãn dùng chung `让我再仔细想想/no`. Các khoá đều xuất hiện nguyên văn trong script (test `real_overlay_and_keys_in_repository_scripts` xanh).

### Kích hoạt NPC (xác minh)

Quét chuỗi đường dẫn GBK `\script\…\巴陵_职能_*.lua` trong toàn bộ 580 file dưới `data/server/maps/两湖区/巴陵县` (`Region_S.dat` v_xxx): **0 kết quả**; map chỉ có 5 NPC tuyển gốc (`巴陵县_{唐门弟子,天王帮众,峨嵋弟子,武当弟子,天忍教徒}对话.lua`, mỗi chuỗi 1 lần). Vậy 5 script mới đã port và test được qua engine nhưng **chưa có NPC instance nào trong map Ba Lăng trỏ tới** — lát map/NPC sau; không tự chế cơ chế gán NPC mới, không sửa dữ liệu map. *(Trạng thái trước T2-2c; từ T2-2c 5 NPC này đã có instance trong map, xem mục T2-2c cuối file.)*

### Test

- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp` mở rộng từ 4 lên 9 phái (thêm trường `gate` — 5 phái mới dùng `enroll_select` thay `yes` — và `block_skill`). Với từng phái mới: tên/ReqLevel từng chiêu khớp `Skills.txt`; lv1 và lv9 đúng hệ bị chặn; mọi hệ sai (lv10 và lv60) bị chặn; nam và nữ đều được (không điều kiện giới tính); Thiếu Lâm có sẵn 斩龙决 (29) ở lv10 bị chặn và không đổi gì; `main`→`Talk(enroll_select)`→`Say(go/no)`; sau `go`: đúng tên Hán, task slot=10, camp/cur_camp, rank, rev_pos đúng hằng, fight_state 0, đúng 1 thông báo nhập môn không chữ Hán, tập chiêu non-basic **đúng bằng** tập `add_xx(10)` (cấp 0); `go` lặp không nhân đôi; world 103/183/154/131/115 chưa nạp → `warped=None`, người chơi còn ở world 53 + “Bản đồ N chưa được tải”, phái/chiêu vẫn ghi; nạp thử world đích → `warped=Some((world,x*32,y*32))`; kiểm văn bản `SetFaction < AddMagic < Msg2Player < NewWorld` (ghi trước warp); người thuộc phái khác (lv30) nói chuyện không nhận chiêu (với Thúy Yên trước Cái Bang là hội thoại `Talk` 2 trang nên điều kiện đối chiếu nới thành `Select|Talk`).
- `listen::tests::baling_main_route_dialogs_have_no_han_over_protocol` mở rộng 12 → 17 NPC: qua giao thức thật, 10 phái nói chuyện với 5 NPC mới đều hiện tên người nói tiếng Việt, không lộ chữ Hán; nhập môn qua `talk`/`choose 0` ra đúng phái và đúng tập chiêu (10,14 / 63,65 / 99,102 / 169,179 / 119,122) kèm thông báo “Hoan nghênh bạn …”.
- Fail-trước: đổi tạm `rank: 49` thành 48 ở case Ngũ Độc làm ma trận rớt ở `assert_eq!(pv.stats.rank, …)` (`left 49, right 48`), đổi lại thì xanh.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q` trực tiếp: mọi nhóm test `ok`, 0 failed (gameserver 125, jx-data 92, giao thức 10, còn lại 7/2/1/14/10).

- Sửa chữ T2-1fix-doc: chỉ lại vị trí nút `Uworld1000_knowmagic` (nút thứ 3 hộp thoại xác nhận `enroll_select`, không phải nhánh xuất sư); đổi `血刀毒杀` → `血手毒杀` (tên chiêu 65 đúng theo `data/server/settings/Skills.txt`, Req 20) trong `巴陵_职能_五毒散人.lua` và khoá overlay tương ứng (bản dịch giữ nguyên).

## T2-2a — nạp world 13 (峨嵋派 / Nga Mi) cho NPC tuyển Nga Mi ở Ba Lăng

- Vấn đề: script đóng băng ở T2-1 `巴陵县_峨嵋弟子对话.lua` gọi `NewWorld(13, 1898, 4978)` + `SetRevPos(13,13)`, nhưng world 13 không có trong `WorldSet.ini` nên `warped=None` (người chơi ở lại Ba Lăng dù đã vào phái). Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ và test.
- Đường dẫn world 13 (kiểm bằng `data/{server,client}/settings/MapList.ini`, GBK: `13=西南北区\峨嵋派\峨嵋派`; đúng tiền tố khu vực `西南北区`, không ở `两湖区`). `.wor` có trong cả hai pak: `\maps\西南北区\峨嵋派\峨嵋派.wor` (server1 `pak/maps.pak`: 292 B; `Client_VLTK/data/maps.pak`: 305 B). `MapList.ini` (server/client) đã có sẵn `13=`, giữ nguyên.
- `data/server/maps/WorldSet.ini`: thêm `World47=13`, `Count=48` (slot 47, CRLF giữ nguyên). Map phụ của Nga Mi (猛虎洞穴迷宫 — chỉ có sẵn minimap jpg trong repo) không nạp.

### Kê khai nguồn (chỉ đọc; trích bằng tool nhỏ ngoài repo dựa trên `jx-pak` — cùng kiểu M2.2-exit)

Tool: crate cargo phụ `ext2` ở thư mục tạm, phụ thuộc `crates/jx-pak` theo đường dẫn; lệnh `get <root> <package.ini> <vpath> <out>` trích 1 file, `scan <root> <package.ini> <base> Region_S|Region_C x0 y0 x1 y1 [out]` quét lưới rect, tên đường dẫn mã hoá GBK + `file_name_to_id` (`package.ini` của `server1` và `Client_VLTK`). Tái lập: đọc `.wor` → quét `\maps\西南北区\峨嵋派\峨嵋派\v_<yyy>\<xxx>_Region_{S,C}.dat`. Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm chỉ chứa client/maps/…/峨嵋派> ground` rồi chỉ chép file **chưa có** trong repo (pak-export ghi đè nếu xuất thẳng vào `data/`, nên xuất ra thư mục tạm).

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak`, `rect=100,144,169,172` (70×29 = 2030 ô; boot báo `2030 regions`) | `data/server/maps/西南北区/峨嵋派/峨嵋派.wor` | 1 | 292 B |
| Server Region_S | `server1/pak/maps.pak`, quét toàn lưới rect, pak có 847 ô | `data/server/maps/西南北区/峨嵋派/峨嵋派/v_<y>/<x>_Region_S.dat` | 847 | 1.811.051 B |
| Client `.wor` | `Client_VLTK/data/maps.pak`, cùng rect `100,144,169,172` | `data/client/maps/西南北区/峨嵋派/峨嵋派.wor` | 1 | 305 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, quét toàn lưới rect, pak có 1008 ô | `data/client/maps/西南北区/峨嵋派/峨嵋派/v_<y>/<x>_Region_C.dat` | 1008 | 7.658.068 B |
| Client sprite | `pak-export ground`: 173 tên sprite từ Region_C; 172 có trong pak, thiếu `\system\spr\RegionTileDefault.spr` (như M2.1/M2.2-exit) | `data/client/游戏资源/...` | 49 file **mới** (16 đã có và giống hệt; 107 đã có nhưng nội dung khác → giữ bản repo, không ghi đè) | 5.117.315 B |
| **Tổng** | | | **1906 file** (+1 sửa `WorldSet.ini`) | **14.587.031 B ≈ 14,6 MB** |

- Dưới ngưỡng ~2500 file. Mỗi phía riêng: server 848 file, client 1009 file mới (gồm 1 `.wor`, chưa tính sprite).
- Quét viền ngoài rect (90,135..180,185) cả hai phía cho **thêm đúng 16 ô giống nhau ở cả server lẫn client** nằm ngoài rect: `(x,y)` = (147,173) (148,173) (149,173) (151,173) (151,174) (152,173) (152,174) và (170,164..168) (171,164..167). **Không trích**: nằm ngoài rect `.wor` nên không được trích. Chính xác hơn: `region.rs` đọc mọi `_Region_S.dat` dưới thư mục map, **không lọc theo rect**; các ô ngoài rect không bị loader đọc chỉ vì chúng không được trích vào repo (không có file), còn client dùng rect của `.wor`. Nêu để người duyệt biết nếu muốn mở rộng.
- Điểm đến `NewWorld(13, 1898, 4978)` → `(60736, 159296)` nằm ở Region `(118, 155)`: có `v_155/118_Region_S.dat` và `v_155/118_Region_C.dat`; ô đích đi được (`jx_data::is_blocked` = false, xác nhận trong test).
- Thư mục client `西南北区/峨嵋派/` trước đó chỉ có 2 minimap jpg (`峨嵋派24.jpg`, `猛虎洞穴迷宫24.jpg`, giữ nguyên); phía server chưa có gì.

### Boot / test

- Boot server (DB tạm `JX_DB_PATH`, cổng 0): `worlds 48 listed, 44 loaded`; `ok  world  13  slot 47  2030 regions  indoor=false  西南北区\峨嵋派\峨嵋派`; map nạp `world  13  847 cells  559 npcs`; `loaded 42 maps, 12536 cells, 13652 npcs`; `lua files 869`. Còn 4 world thiếu `.wor` như cũ (63, 64, 88, 89).
- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 48 slot, 44 loaded, thêm khẳng định world 13 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: thêm trường `repo_loaded` cho từng case; **chỉ Nga Mi `repo_loaded: true`**, các phái khác (Võ Đang, Thiên Nhẫn, Thiên Vương, 5 phái T2-1fix) giữ nguyên kỳ vọng cũ (tập nạp giả `{53}` ⇒ `warped=None` + “Bản đồ N chưa được tải”; Võ Đang 81 và Thiên Vương 59 vẫn kiểm warp ở nhánh `loaded_dest` như trước). Với Nga Mi, test dùng `crate::boot::boot` + `crate::region::load_map` trên dữ liệu repo thật (slot world 13 phải có trong `WorldSet.ini`, `cells > 0`), chạy `go()` thật của script ⇒ `warped == Some((13, 1898*32, 4978*32))`, người chơi ở `(13, 60736, 159296)`, không có thông báo “chưa được tải”, Region_S đích tồn tại và ô đích không bị chặn; vẫn kiểm phái/chiêu 80/rank 13/rev (13,13)/số thông báo, `go` lặp không nhân đôi.
- Đã kiểm fail-trước: tạm gỡ `World47=13`/`Count=48` (giữ nguyên dữ liệu map) thì cả hai test rớt — boot `left: 47, right: 48`, ma trận `峨嵋派: world 13 missing from WorldSet`; khôi phục entry thì xanh (so với `cmp` byte).
- Test hiện có không đổi (kỳ vọng Nga Mi trong `baling_main_route_dialogs_have_no_han_over_protocol` chỉ kiểm phái/chiêu, không kiểm warp) vẫn xanh.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DB_PATH=<file tạm>` cổng 0): tạo tài khoản + nhân vật, đặt trong DB tạm `level=10, series=2, sex=1` và đặt cạnh NPC `峨嵋锦衣尼` (id 448 ở Ba Lăng `(52374,101894)`), `talk 448` → `choose 0` → `choose 0`: server trả `msg Chào mừng ngươi gia nhập Nga Mi phái, trở thành Bố y ni!`, `skill 80 0 20 10`, `warp 13 60736 159296`; DB sau đó `world=13, x=60736, y=159296, faction=峨嵋派, rev_world=13, rev_index=13`.
- Ảnh: `out/shots/m2-emei.png` (local, `out/` đã gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT`, nhân vật `EmeiHero` lv10 đã vào Nga Mi và đứng ở điểm đến) thấy đường đá, đèn đá, mái ngói, cây thông, minimap nhãn `峨嵋派`, toạ độ `607, 1592`; terrain không vỡ hình; log client 0 dòng `missing sprite`. Lần này màn hình máy không khoá nên `JX_SHOT` thường chụp được, **không dùng hook offscreen**, không sửa `bins/client`. Nhãn minimap vẫn là chữ Hán (danh sách tên Việt của minimap chưa có Nga Mi, như Thành Đô; không mở rộng).
- Ghi nhận: `HANDOFF.md` sửa số liệu world (47/43/41 → 48/44/42, thêm world 13) và hai câu nói world 13 chưa nạp (mục T2-1) cho khớp. Mục T2-1 ở trên (bảng/đoạn “world 13 … chưa nạp”) mô tả trạng thái **trước** lát này.

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Nga Mi/overlay/engine. Chưa nạp map phụ và script NPC/trap bên trong Nga Mi (T2 sau). Commit **local-only, chưa push** (GitHub Actions đang hạn chế theo quyết định của chủ dự án).


## T2-2b — nạp world 49 (天忍教室内3 / Thiên Nhẫn) cho NPC tuyển Thiên Nhẫn ở Ba Lăng

- Vấn đề: script đóng băng ở T2-1 `巴陵县_天忍教徒对话.lua` gọi `NewWorld(49, 1644, 3215)` + `SetRevPos(49,28)`, nhưng world 49 không có trong `WorldSet.ini` nên `warped=None`. Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ, tên Việt minimap và test.
- Đường dẫn world 49 (kiểm bằng `data/{server,client}/settings/MapList.ini`, GBK): `49=中原北区\天忍教\天忍教室内3`, `49_name=天忍教室内第三层` (tầng 3 trong nhà của Thiên Nhẫn, **không** có map lá tên `天忍教`; các tầng khác là world 45/46/47/48/50/51/52/102 chưa nạp). `.wor` có ở cả hai pak: `\maps\中原北区\天忍教\天忍教室内3.wor` (server1 `pak/maps.pak`: 328 B; `Client_VLTK/data/maps.pak`: 330 B). `MapList.ini` đã có `49=`, giữ nguyên.
- `data/server/maps/WorldSet.ini`: thêm `World48=49`, `Count=49` (slot 48 ngay sau `World47=13`, CRLF giữ nguyên).

### Kê khai nguồn (chỉ đọc; cùng tool `ext2` dựa trên `jx-pak` như T2-2a, dựng lại ngoài repo)

`.wor` (cả hai phía giống nhau về rect): `IsInDoor=1`, `rect=99,93,114,102` (16×10 = 160 ô). Quét lưới rect rồi quét viền (80,80..130,120) cho kết quả **y hệt** (không có ô nào ngoài rect, cả hai phía).

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak` | `data/server/maps/中原北区/天忍教/天忍教室内3.wor` | 1 | 328 B |
| Server Region_S | `server1/pak/maps.pak`, pak có 94/160 ô | `.../天忍教室内3/v_<y>/<x>_Region_S.dat` | 94 | 199.146 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` | `data/client/maps/中原北区/天忍教/天忍教室内3.wor` | 1 | 330 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, pak có 95/160 ô | `.../天忍教室内3/v_<y>/<x>_Region_C.dat` | 95 | 841.168 B |
| Client sprite | `pak-export ground`: 82 tên sprite từ Region_C, cả 82 có trong pak (0 thiếu) | `data/client/游戏资源/...` | 39 file **mới** (1 đã có và giống hệt; 42 đã có nhưng khác nội dung → giữ bản repo, không ghi đè) | 853.565 B |
| **Tổng** | | | **230 file** (+1 sửa `WorldSet.ini`) | **1.894.537 B ≈ 1,9 MB** |

- Dưới ngưỡng ~2500 file và không bất thường dung lượng (rút gọn hơn nhiều so với world 13). Mỗi phía riêng: server 95 file, client 96 file mới (gồm `.wor`, chưa tính sprite).
- Vì map ở tầng trong nhà, 66 ô rect trống ở server / 65 ở client là ô không có Region (cùng kiểu M2.2-exit); loader chỉ đọc file có sẵn.
- Điểm đến `NewWorld(49, 1644, 3215)` → `(52608, 102880)` nằm ở Region `(102, 100)`: có `v_100/102_Region_S.dat` và `v_100/102_Region_C.dat`; ô đích đi được (`jx_data::is_blocked` = false, xác nhận trong test).
- Thư mục client `中原北区/天忍教/` trước đó chỉ có các minimap jpg của Thiên Nhẫn (giữ nguyên, trong đó `天忍教室内324.jpg` dùng cho minimap world 49); phía server chưa có gì.

### Boot / test

- Boot server (DB tạm `JX_DB_PATH`, cổng 0): `worlds 49 listed, 45 loaded`; `ok  world  49  slot 48  160 regions  indoor=true  中原北区\天忍教\天忍教室内3`; map nạp `world  49  94 cells  9 npcs`; `loaded 43 maps, 12630 cells, 13661 npcs`; `lua files 869`. Số 45 = 49 slot trừ 4 world thiếu `.wor` (63, 64, 88, 89); 43 map nạp thật (trước là 42); suy từ log boot thật, không cộng nhẩm.
- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 49 slot, 45 loaded, thêm khẳng định world 49 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: Thiên Nhẫn đổi sang `repo_loaded: true` (cùng nhánh Nga Mi từ T2-2a): `go()` thật trên dữ liệu repo ⇒ `warped == Some((49, 1644*32, 3215*32))`, Region_S đích tồn tại, ô đích đi được, vẫn kiểm phái/chiêu 135/rank 55/rev (49,28)/số thông báo. Các phái chưa nạp khác giữ kỳ vọng cũ (`warped=None` + “Bản đồ N chưa được tải”).
- Đã kiểm fail-trước: tạm gỡ `World48=49`/`Count=49` (giữ nguyên dữ liệu map) thì cả hai test rớt — boot `left: 48, right: 49`, ma trận `天忍教: world 49 missing from WorldSet`; khôi phục entry (so với bản lưu) thì xanh.
- `bins/client/src/minimap.rs`: `display_map_name` thêm `峨嵋派` → `Nga Mi` (world 13) và `天忍教室内3` → `Thiên Nhẫn` (world 49). Khoá theo đúng lá thư mục thật (không có lá `天忍教`); không đụng lá `天忍教室外`/`天忍教室内1`… nên các tầng khác chưa nạp không bị đổi tên. Test `display_map_name_covers_loaded_tier1_maps` thêm hai ca `13` và `49`, cùng khẳng định không còn chữ Hán.
- Test hiện có không đổi vẫn xanh.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng 0): tạo tài khoản + nhân vật `TianHero`, đặt trong DB tạm `level=10, series=3, sex=1` và đặt cạnh NPC `天忍死士` (id 483 ở Ba Lăng `(51831,101223)`), `talk 483` → `choose 0` → `choose 0`: server trả `msg Gia nhập Thiên Nhẫn giáo, trở thành một sát thủ.`, `skill 135 0 20 10`, `warp 49 52608 102880`; DB sau đó `world=49, x=52608, y=102880, faction=天忍教, rev_world=49, rev_index=28`.
- Ảnh: `out/shots/m2-tianren.png` (local, `out/` đã gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT`, không hook offscreen, không sửa `bins/client` ngoài `minimap.rs`) thấy nhân vật đứng ở điểm đến trong sảnh đá có thảm đỏ, đèn đá, trụ lam; minimap nhãn **`Thiên Nhẫn`** (tên Việt), toạ độ `526, 1028`; terrain không vỡ hình; log client 0 dòng `missing sprite`, minimap jpg nạp `512x384`, pathfind nạp 95 lưới vật cản.
- Ghi nhận: nhãn Nga Mi ở ảnh `m2-emei.png` (T2-2a) là chữ Hán vì chụp trước khi có tên Việt; hiện đã có `Nga Mi`.

### Sửa chữ theo verifier T2-2a

- `HANDOFF.md` dòng cấu trúc `data/server` và mục 7.1: “864 script Lua (861 gốc + 3 thêm…)” → “869 script Lua (861 gốc + 3 portal/xa phu + 5 của T2-1fix)”, khớp `git ls-files` (869 `.lua`) và boot `lua files 869`. `BAO_CAO.md:33` đổi cùng diễn đạt. Các dòng lịch sử ở mục M-trước ghi số 864 đúng thời điểm đó nên giữ nguyên.
- Mục T2-2a (viền 16 ô) sửa câu kỹ thuật: `region.rs` đọc mọi `_Region_S.dat` dưới thư mục map, **không lọc theo rect**; các ô ngoài rect không được trích nên loader không đọc chúng, còn client dùng rect của `.wor`.
- `HANDOFF.md`: số world 48 listed/44 slot/42 map → 49/45/43 (đã xác nhận bằng boot thật), thêm 49 Thiên Nhẫn vào danh sách map đã nạp, sửa hai câu nói world 49 chưa nạp (mục T2-1) và thêm Nga Mi/Thiên Nhẫn vào ghi chú tên Việt minimap.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q` trực tiếp (exit 0, mọi nhóm test `ok`, 0 failed; gameserver 125).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Thiên Nhẫn/overlay/engine. Chưa nạp các tầng khác của Thiên Nhẫn (world 45–48, 50–52, 102) và script NPC/trap bên trong. Commit **local-only, chưa push** (GitHub Actions đang hạn chế theo quyết định của chủ dự án).


## T2-2c — kích hoạt 5 NPC tuyển Thiếu Lâm / Ngũ Độc / Thúy Yên / Côn Lôn / Cái Bang trong map Ba Lăng (world 53)

**Phương án đã chọn: chèn mục NPC vào dữ liệu `Region_S.dat` của repo** (đúng mô hình gốc: NPC nằm trong file region). Không dùng cơ chế dự phòng `ExtraNpc.txt`, không sửa code production (`region.rs`/`combat.rs`/`listen.rs` chỉ thêm test), không sửa script/overlay/engine.

### Bằng chứng định dạng (vì sao chèn nhị phân an toàn)

- Dữ liệu map của server1 không nằm ở thư mục rời mà trong `server clone/server1/pak/maps.pak` (XPack, 87245 mục, danh sách ở `pak/maps.pak.txt` cột `FileName`/`Size`/`InPakSize`/`ComprFlag`/`CRC`). Trích **chỉ đọc** 577 file `\maps\两湖区\巴陵县\v_xxx\xxx_region_s.dat` bằng crate `jx-pak` của repo (id = `file_name_to_id` của đường dẫn GBK); không ghi gì vào server1.
- Bố cục `Region_S.dat` (khớp `region.rs::section`): `u32 count` (=6), bảng `count × (u32 offset, u32 length)` với offset tính từ cuối bảng, rồi các section nối liền theo thứ tự chỉ số; section rỗng ghi `(0,0)`. Section 0 = lưới vật cản (2048 byte), 1 = trap (`12 + 8n` byte), 2 = NPC (`u32 count` + 8 byte 0 + mỗi mục 60 byte cố định + `script_len` byte chuỗi GBK kết thúc NUL), 3–5 rỗng. **Không có checksum/chữ ký ở phạm vi file** (CRC chỉ nằm trong chỉ mục pak); không nén.
- Kiểm vòng tròn bằng bộ phân tích/dựng lại độc lập (script Python ngoài repo, tách section → dựng lại với offset tuần tự): **580/580 file repo và 577/577 file server1 dựng lại giống từng byte** ⇒ hiểu đúng định dạng, chèn an toàn.
- Khác biệt repo vs server1: 212 file giống hệt, 365 file khác (server1 là bản map khác — tổng 845 NPC so với 1158 trên cùng 577 file; trap cũng khác, ví dụ `v_100/098` ở server1 không có section trap còn repo có 28 byte trap). **Vì vậy không chép file nào của server1**: chỉ trích đúng các bản ghi NPC có script `巴陵_职能_*` (nguyên 60 byte cố định + chuỗi script, gồm template/loại/toạ độ/hướng/trường chưa dùng) rồi nối vào section 2 của file repo tương ứng; công cụ khẳng định section 0 và 1 của file repo không đổi, chỉ section 2 đổi (count + bản ghi) và offset/length section 2 được dựng lại.
- Server1 chứa đúng **5** bản ghi như vậy (quét 577 file, chuỗi script GBK), mỗi bản ghi nằm ở một file region riêng.

### 5 NPC đã gắn (template / toạ độ / script)

Tất cả `kind=3`; đường dẫn script đầy đủ dạng `\script\两湖区\巴陵县\npc\<tên>.lua`.

| NPC | template | (x, y) | file region repo (kích thước) | script |
|---|---|---|---|---|
| 少林罗汉 | 189 | (50936, 100144) | `v_097/099_Region_S.dat` (2100→2221 byte) | `巴陵_职能_少林罗汉.lua` |
| 五毒散人 | 186 | (51891, 102620) | `v_100/101_Region_S.dat` (2100→2221) | `巴陵_职能_五毒散人.lua` |
| 翠烟花使 | 171 | (50608, 102481) | `v_100/098_Region_S.dat` (2128→2249; section trap 28 byte giữ nguyên) | `巴陵_职能_翠烟花使.lua` |
| 昆仑护法 | 309 | (50439, 100656) | `v_098/098_Region_S.dat` (2223→2332; thêm cạnh 顺水) | `巴陵_职能_昆仑护法.lua` |
| 丐帮弟子 | 103 | (51214, 99970) | `v_097/100_Region_S.dat` (2222→2331; thêm cạnh 酒店老板) | `巴陵_职能_丐帮弟子.lua` |

Cả 5 toạ độ nằm trong đúng region của file (`x/512`, `y/1024` khớp tên thư mục/file) và ô đứng không bị chặn theo lưới vật cản của repo (kiểm bằng test). Template 189/186/171/309/103 đều có trong `NpcS.txt` của repo.

### Số NPC world 53 trước/sau

Trước **1164** (đếm 580 file bằng bộ phân tích ngoài repo) → sau **1169** (+5 đúng, test khẳng định `== 1169`). Mọi NPC cũ giữ nguyên (cùng script/template/toạ độ); chỉ 5 file region đổi, 575 file còn lại không đụng (`git status`).

### Test chứng minh gặp được trong game

- `region::tests::baling_region_files_carry_exactly_five_new_faction_recruiters`: `load_map` world 53 ⇒ đúng 1169 NPC, đúng 5 mục có script `巴陵_职能_`, mỗi mục khớp tuple (template, x, y, kind=3, script) trích từ server1 và ô đứng đi được; NPC cũ `酒店老板` vẫn đúng (212, 51371, 99857).
- `listen::tests::baling_map_recruiters_are_met_and_join_over_protocol_with_real_map_npcs`: NPC dựng bằng đường nạp thật `boot` → `load_map` → `build_npcs` (không tự insert NPC trong test); tìm từng NPC theo script, đặt nhân vật đúng hệ lv10 cạnh NPC (Thiếu Lâm hệ 0, Ngũ Độc 1, Thúy Yên 2 nữ, Côn Lôn 4, Cái Bang 3 — cả 5 phái), `talk <id>` ⇒ lời chào đúng người nói tiếng Việt, không chữ Hán; `choose 0` đến khi vào phái ⇒ faction Hán đúng, tập chiêu đúng (10,14 / 63,65 / 99,102 / 169,179 / 119,122), **không có dòng `warp`** (world đích chưa nạp, giữ kỳ vọng T2-1fix) và có “chưa được tải”, vị trí vẫn ở world 53 và đã lưu qua store; đứng xa NPC 1000 đơn vị ⇒ `fail too_far`.
- `listen::tests::baling_map_keeps_the_original_npcs_after_recruiters_were_added`: tổng 1169, trong đó 1164 NPC không phải nhà tuyển mới; nói chuyện thật với Đường Môn thị vệ cũ (nạp từ map) vẫn ra đúng thoại.
- `tests/protocol_persistence.rs::baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp`: chạy **binary gameserver thật** qua TCP (boot đọc dữ liệu repo): nhân vật Thiếu Lâm (hệ 0) và Cái Bang (hệ 3) lv10 ở cạnh NPC, `npcs` liệt kê “少林罗汉”/“丐帮弟子”, `talk` ⇒ `dlg_text`, `choose 0` ⇒ `stats` có `faction=少林派`/`faction=丐帮`, không `warp`.
- Fail-trước: tạm `git stash` dữ liệu map ⇒ hai test `listen` mới rớt với `left: 1164, right: 1169`; khôi phục ⇒ xanh.

### Công cụ và giới hạn

- Công cụ trích/chèn là script Python + một crate Rust nhỏ dùng `jx-pak` đặt **ngoài repo** (thư mục scratchpad của phiên, không commit); thuật toán: tách section → nối bản ghi vào section 2 → dựng lại offset tuần tự; dựng lại được từ `maps.pak` của server1 nếu cần.
- Giới hạn: world đích 103/183/154/131/115 chưa nạp ⇒ vào phái được nhưng ở lại Ba Lăng (`warped=None`); chưa xác minh bằng client đồ hoạ (chỉ xác minh server/giao thức; hình hiển thị NPC phụ thuộc template/NpcRes ở client); 365 file region khác server1 không bị động tới; không nạp map môn phái nào.
### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp: mọi nhóm `ok`, 0 failed (gameserver 128, jx-data 92, giao thức 11, còn lại 7/2/1/14/10).

- Commit **local-only, chưa push** (theo quy định lượt này).


## T2-2d — nạp world 103 (少林派 / Thiếu Lâm) cho NPC tuyển Thiếu Lâm ở Ba Lăng

- Vấn đề: script `巴陵_职能_少林罗汉.lua` (T2-1fix, được kích hoạt thật ở T2-2c) gọi `NewWorld(103, 1845, 2983)` + `SetRevPos(103,51)`, nhưng world 103 không có trong `WorldSet.ini` nên `warped=None`. Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ, tên Việt minimap và test.
- Đường dẫn world 103 (kiểm bằng `data/{server,client}/settings/MapList.ini`, GBK): `103=中原北区\少林派\少林派` (không có dòng `103_name`). Lá thư mục là **`少林派`** (đúng tên môn phái, không phải tên chùa khác), không trùng lá với map đã nạp khác (kiểm bằng `find`). `.wor` có ở cả hai pak: `\maps\中原北区\少林派\少林派.wor` (server1 `pak/maps.pak`: 140 B; `Client_VLTK/data/maps.pak`: 138 B; hai bản chỉ khác dòng `event=` — server `少林派`, client `丐帮` — nên **mỗi phía dùng `.wor` của chính nó**). `MapList.ini` (server/client) đã có `103=`, giữ nguyên.
- `.wor` hai phía cùng `rect=78,81,124,113` (47×33 = 1551 ô), không có `IsInDoor` (ngoài trời).

### Kê khai nguồn (chỉ đọc; trích bằng tool `ext2` ngoài repo dựa trên `jx-pak`, giống T2-2a/T2-2b)

Tool: crate cargo phụ `ext2` ở thư mục tạm (phụ thuộc `crates/jx-pak` theo đường dẫn), lệnh `get <root> <package.ini tuyệt đối> <vpath> <out>` và `scan <root> <package.ini> <base> Region_S|Region_C x0 y0 x1 y1 [out]`; tên đường dẫn mã hoá GBK + `file_name_to_id`. Tái lập: đọc `.wor` → quét `\maps\中原北区\少林派\少林派\v_<yyy>\<xxx>_Region_{S,C}.dat`. Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/中原北区/少林派/少林派> ground`, rồi chỉ chép file **chưa có** trong repo (xuất ra thư mục tạm vì pak-export ghi đè). Mọi trích xuất làm trước vào thư mục tạm; phần dưới là số đo từ đó, trước khi chép vào repo.

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak` | `data/server/maps/中原北区/少林派/少林派.wor` | 1 | 140 B |
| Server Region_S | `server1/pak/maps.pak`, quét rect: pak có 1108/1551 ô | `.../少林派/少林派/v_<y>/<x>_Region_S.dat` | 1108 | 2.394.438 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` | `data/client/maps/中原北区/少林派/少林派.wor` | 1 | 138 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, quét rect: pak có 1220/1551 ô | `.../少林派/少林派/v_<y>/<x>_Region_C.dat` | 1220 | 8.471.089 B |
| Client minimap | `Client_VLTK/data/maps.pak` `\maps\中原北区\少林派\少林派24.jpg` (minimap load theo `<tên lá>24.jpg`) | `data/client/maps/中原北区/少林派/少林派24.jpg` | 1 | 459.349 B |
| Client sprite | `pak-export ground`: 128 tên sprite từ Region_C; 127 có trong pak, thiếu `\system\spr\RegionTileDefault.spr` (như các lát trước) | `data/client/游戏资源/...` | 32 file **mới** (27 đã có và giống hệt; 68 đã có nhưng nội dung khác → giữ bản repo, không ghi đè) | 7.707.117 B |
| **Tổng** | | | **2363 file** (+1 sửa `WorldSet.ini`) | **19.032.271 B ≈ 19,0 MB** (server 2.394.578 B/1109 file, client 8.930.576 B/1222 file, sprite 7.707.117 B/32 file) |

- Dưới ngưỡng ~2500 file; dung lượng cùng bậc với world 13 (14,6 MB), không bất thường. Mỗi phía riêng: server 1109 file, client 1222 file (gồm `.wor` + minimap jpg, chưa tính 32 sprite).
- Quét viền rộng (60,60..150,140) phía server cho đúng 1108 ô (không có ô nào ngoài rect); phía client cho **1 ô ngoài rect**: `v_139/076_Region_C.dat` (x=76,y=139). **Không trích** (nằm ngoài rect `.wor`; server không có ô tương ứng).
- Điểm đến `NewWorld(103, 1845, 2983)` → `(59040, 95456)` nằm ở Region `(115, 93)`: có `v_093/115_Region_S.dat` (2189 B) và `v_093/115_Region_C.dat` (9270 B) trong dữ liệu trích. Ô đích đi được: xác nhận bằng `jx_data::is_blocked` trong test ma trận (mục Test dưới).
- Phía client repo trước đó chưa có thư mục `中原北区/少林派`; phía server cũng chưa có. Sprite của môn phái `美术图素/门派/少林派/...` đã có sẵn một phần trong repo.

- `data/server/maps/WorldSet.ini`: thêm `World49=103`, `Count=50` (slot 49 ngay sau `World48=49`, CRLF giữ nguyên; diff đúng 2 dòng).

### Boot / test

- Boot server (DB tạm `JX_DB_PATH`, cổng 0, chạy thật): `worlds 50 listed, 46 loaded`; `ok  world 103  slot 49  1551 regions  indoor=false  中原北区\少林派\少林派`; map nạp `world 103  1108 cells  1009 npcs`; `loaded 44 maps, 13738 cells, 14675 npcs`; `lua files 869`. 46 = 50 slot trừ 4 world thiếu `.wor` (63, 64, 88, 89); 44 map nạp thật (trước 43). Suy từ log boot thật, không cộng nhẩm.
- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 50 slot, 46 loaded, thêm khẳng định world 103 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: Thiếu Lâm đổi sang `repo_loaded: true`: `go()` thật trên dữ liệu repo ⇒ `warped == Some((103, 1845*32, 2983*32))`, người chơi ở `(103, 59040, 95456)`, Region_S đích (115,93) tồn tại và ô đích đi được (`jx_data::is_blocked` = false), vẫn kiểm phái 少林派/chiêu 14,10/rank 1/camp 1/rev (103,51)/số thông báo, `go` lặp không nhân đôi. Các phái chưa nạp khác (Ngũ Độc, Thúy Yên, Côn Lôn, Cái Bang, Võ Đang/Thiên Vương nhánh `loaded_dest` như cũ) giữ kỳ vọng `warped=None` + “Bản đồ N chưa được tải”.
- `tests/protocol_persistence.rs::baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp` (binary gameserver thật qua TCP, boot đọc dữ liệu repo): nhân vật Thiếu Lâm (hệ Kim, series 0, lv10) tìm NPC `少林罗汉` thật trong world 53 bằng `npcs`, `talk` → `choose 0` đến khi vào phái: đúng một dòng `warp 103 59040 95456`; sau `logout`, DB tạm có `world=103, x=59040, y=95456, faction=少林派, rev_world=103, rev_index=51`. Cái Bang vẫn không có `warp` (world 183 chưa nạp).
- Đã kiểm fail-trước: tạm khôi phục `WorldSet.ini` về bản cũ (49 slot, không có world 103; dữ liệu map giữ nguyên) thì cả ba test rớt — boot `left: 49, right: 50`, ma trận `少林派: world 103 missing from WorldSet`, giao thức `left: [] right: ["warp 103 59040 95456"]`; khôi phục entry (so bằng `cmp` với bản lưu) thì xanh.
- `listen::tests::baling_map_recruiters_are_met_and_join_over_protocol_with_real_map_npcs` (T2-2c, trong tiến trình, tập world nạp giả chỉ có 53) không đổi và vẫn xanh: Thiếu Lâm ở đó vẫn `chưa được tải` vì test cố ý chỉ nạp world 53.
- `bins/client/src/minimap.rs`: `display_map_name` thêm `少林派` → `Thiếu Lâm`; khoá theo lá thư mục thật `少林派` (thư mục cha cũng tên `少林派` nhưng chỉ lá được dùng; không trùng lá với map nạp khác). Test `display_map_name_covers_loaded_tier1_maps` thêm ca `103`, khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng 0, script Python ngoài repo): tạo tài khoản + nhân vật `ShaoHero` (series 0, sex 0), đặt trong DB tạm `level=10`, `world=53`, `(50936,100144)` cạnh NPC id 391 `少林罗汉`; `talk 391` → `choose 0` → `choose 0`: server trả `msg Hoan nghênh bạn gia nhập Thiếu Lâm, trở thành Tảo Địa tăng! Học được Hàng Long Bất Vũ, Kim Cang Phục Ma`, `skill 14 0 20 30`, `skill 10 0 20 10`, `warp 103 59040 95456`; DB sau đó `world=103, x=59040, y=95456, faction=少林派, rev_world=103, rev_index=51`.
- Ảnh: `out/shots/m2-shaolin.png` (local, `out/` đã gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT`, nhân vật `ShaoHero` lv10 đã vào Thiếu Lâm và đứng ở điểm đến) thấy đường đá sỏi, cây, mái ngói tối màu; minimap nhãn **`Thiếu Lâm`** (tên Việt), toạ độ `590, 954`; terrain không vỡ hình; log client 0 dòng `missing sprite`, minimap jpg nạp `1504x1056`, pathfind nạp 1220 lưới vật cản.
- Cách chụp: màn hình máy đang khoá nên `JX_SHOT` mặc định (surface cửa sổ) không ra ảnh; dùng hook offscreen tạm thời trong `bins/client/src/main.rs` (camera `RenderTarget::Image` + `IsDefaultUiCamera`, env `JX_OFFSCREEN=800x600`, chụp sau 5 s theo đồng hồ thực, bỏ điều kiện “có NPC trong tầm” vì điểm đến Thiếu Lâm không có NPC trong bán kính client nên `registry.active` rỗng), rồi **khôi phục `main.rs` bằng `git checkout` — hook không nằm trong commit**.
- Ghi nhận ngoài phạm vi: log client có `WARN audio: no music configured for map 103` (chưa có nhạc cho world 103; không sửa trong lát này).

### Sửa HANDOFF

- `HANDOFF.md`: cấu trúc `data/server` 49 listed/45 có `.wor`/43 map nạp → **50/46/44**, thêm `103 Thiếu Lâm` vào danh sách map đã nạp; các câu mục 5 về world đích chưa nạp nay còn 115/131/154/183 (103 đã nạp, Thiếu Lâm warp thật), thêm Thiếu Lâm vào ghi chú tên Việt minimap. Số script Lua: đếm lại bằng `git -c core.quotepath=false ls-files data/server | grep -c '\.lua$'` = **869** = boot `lua files 869`, khớp câu HANDOFF hiện có nên **không sửa** (lưu ý: không đặt `core.quotepath=false` thì tên Hán bị git bọc dấu nháy và đếm sai thành 9).

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp: mọi nhóm `ok`, 0 failed (gameserver 130, giao thức 11, 92, 14, 10, 7, 2, 1).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Thiếu Lâm/overlay/engine. Không nạp map phụ và script NPC/trap bên trong Thiếu Lâm (T2 sau); 1 ô client ngoài rect (`v_139/076`) không trích. Commit **local-only, chưa push** (GitHub Actions đang hạn chế theo quyết định của chủ dự án).

## T2-2e — nạp world 183 (五毒教 / Ngũ Độc) cho NPC tuyển Ngũ Độc ở Ba Lăng

- Vấn đề: script `巴陵_职能_五毒散人.lua` (T2-1fix, kích hoạt thật ở T2-2c) gọi `NewWorld(183, 1746, 2673)` + `SetRevPos(183,70)`, nhưng world 183 không có trong `WorldSet.ini` nên `warped=None`. Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ, sửa một dòng `MapList.ini`, tên Việt minimap và test.

### Sửa `MapList.ini` dòng 183 (có bằng chứng)

- Repo (`data/server/settings/MapList.ini` và `data/client/settings/MapList.ini`, trích từ pak cũ) ghi `183=江南区\五毒教\五毒教`. Đường dẫn này **không tồn tại** trong pak: index `server1/pak/maps.pak.txt` và `Client_VLTK/data/maps.pak` chỉ có `\maps\江南区\五毒教\五毒.wor` (291 B) và các thư mục `五毒教\五毒\v_*` (không có `五毒教.wor`, không có `五毒教\五毒教\...`). Các `.wor` khác cùng thư mục: `总寨`, `银蟾寨`, `赤蝎寨`, `墨蛛寨`, `青蜈寨`, `金蛇寨`, `战斗金蛇寨`, `入门迷宫`.
- `maplist.ini` thật của server1 (`settings/maplist.ini`) và Client_VLTK (`settings/maplist.ini`) ghi `183=江南区\五毒教\五毒`. Lá thư mục đúng là **`五毒`** (không phải `五毒教`).
- Sửa đúng 1 dòng mỗi file thành `183=江南区\五毒教\五毒`, giữ GBK + CRLF (`git diff --stat`: 1 dòng thay mỗi file). Không có dòng `183_name` bị đổi. Việc này khác chỉ dẫn “giữ nguyên” ban đầu của lát nên đã được orchestrator duyệt rõ ràng trước khi làm.
- Lá thư mục `五毒` không trùng lá với map đã nạp khác.

### Kê khai nguồn (chỉ đọc; trích bằng tool `ext2` ngoài repo dựa trên `jx-pak`, giống T2-2a/b/d)

Tái lập: crate cargo phụ `ext2` (phụ thuộc `crates/jx-pak` theo đường dẫn), lệnh `get <root> <package.ini> <vpath> <out>` và `scan <root> <package.ini> <base> Region_S|Region_C x0 y0 x1 y1 [out]`; đường dẫn mã hoá GBK + `file_name_to_id`; `base=\maps\江南区\五毒教\五毒`. Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/江南区/五毒教/五毒> ground`, chỉ chép file **chưa có** trong repo.

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak` | `data/server/maps/江南区/五毒教/五毒.wor` | 1 | 291 B |
| Server Region_S | `server1/pak/maps.pak`, rect: pak có 1094/3162 ô | `.../五毒教/五毒/v_<y>/<x>_Region_S.dat` | 1094 | 2.337.226 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` (giống hệt bản server) | `data/client/maps/江南区/五毒教/五毒.wor` | 1 | 291 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, rect: pak có 1918/3162 ô | `.../五毒教/五毒/v_<y>/<x>_Region_C.dat` | 1918 | 11.715.224 B |
| Client minimap | `\maps\江南区\五毒教\五毒24.jpg` | `data/client/maps/江南区/五毒教/五毒24.jpg` | 1 | 858.959 B |
| Client sprite | `pak-export ground`: 311 tên từ Region_C, 310 có trong pak (thiếu `\system\spr\RegionTileDefault.spr` như các lát trước) | `data/client/游戏资源/...` | 129 file **mới** (17 đã có và giống hệt; 164 đã có nhưng khác → giữ bản repo, không ghi đè) | 27.129.513 B |
| **Tổng** | | | **3144 file** (+ `WorldSet.ini` và 2 `MapList.ini` sửa) | **42.041.504 B ≈ 42,0 MB** (server 1095 file/2.337.517 B, client 1920 file/12.574.474 B, sprite 129 file/27.129.513 B) |

- `.wor` hai phía cùng `rect=54,66,115,116` (62×51 = 3162 ô), không `IsInDoor` (ngoài trời), `event=null`.
- **Quy mô 3144 file / 42,0 MB vượt ngưỡng ~3000 đặt ban đầu; lát đã dừng ở bước kê khai (BLOCKED) và orchestrator duyệt tiếp tục**: map ngoài trời lớn hợp lệ, số ô lấy từ index pak, không phải trích tràn; điều kiện duyệt: sprite chỉ đúng 311 tên ground mà Region_C Ngũ Độc tham chiếu, không ghi đè sprite khác nội dung.
- Quét viền rộng (30,40..150,150): server đúng 1094 ô (0 ngoài rect); client 1919 ô, tức **1 ô ngoài rect** (15.108 B), không trích (server không có ô tương ứng).
- Điểm đến `NewWorld(183, 1746, 2673)` → `(55872, 85536)`, Region `(109, 83)`: có `v_083/109_Region_S.dat` (2100 B) và `v_083/109_Region_C.dat` (10.179 B). Ô đi được: xác nhận bằng `jx_data::is_blocked` trong test ma trận.
- Trước lát này repo chưa có thư mục `江南区` ở cả hai phía.

### WorldSet / boot

- `data/server/maps/WorldSet.ini`: thêm `World50=183` (slot 50 ngay sau `World49=103`, CRLF giữ nguyên), `Count=51` (diff đúng 2 dòng).
- Boot thật (`JX_DB_PATH` file tạm, cổng 0): `worlds 51 listed, 47 loaded`; `ok  world 183  slot 50  3162 regions  indoor=false  江南区\五毒教\五毒`; map nạp `world 183  1094 cells  561 npcs`; `loaded 45 maps, 14832 cells, 15236 npcs` (13738 + 1094 = 14832 khớp); `lua files 869`. 47 = 51 trừ 4 world thiếu `.wor` (63, 64, 88, 89). Số đọc từ log boot thật.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 51 slot, 47 loaded, thêm khẳng định world 183 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: Ngũ Độc `repo_loaded: true`: `go()` thật trên dữ liệu repo ⇒ `warped == Some((183, 1746*32, 2673*32))` = `(183, 55872, 85536)`, người chơi ở đó, Region_S đích (109,83) tồn tại và ô đích đi được; vẫn kiểm phái 五毒教/chiêu 63,65/camp 2/rank 49/rev (183,70). Các phái chưa nạp (Thúy Yên, Côn Lôn, Cái Bang) giữ `warped=None` + “Bản đồ N chưa được tải”.
- `tests/protocol_persistence.rs::baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp` (binary gameserver thật qua TCP): thêm nhân vật `Wu` (hệ Mộc, series 1, lv10) tìm NPC `五毒散人` thật trong world 53 (id từ lệnh `npcs`, không tự insert), `talk` → `choose 0` đến khi vào phái: đúng một dòng `warp 183 55872 85536`; DB tạm sau `logout` có `world=183, x=55872, y=85536, faction=五毒教, rev_world=183, rev_index=70`. Phần kiểm DB được tổng quát hoá theo từng nhân vật (Thiếu Lâm vẫn `(103, 59040, 95456, 少林派, 103, 51)`); Cái Bang vẫn không có `warp`.
- Fail-trước: tạm khôi phục `WorldSet.ini` về bản HEAD (50 slot, không có world 183; dữ liệu map giữ nguyên) thì cả ba test rớt: boot `left: 50, right: 51`, ma trận `五毒教: world 183 missing from WorldSet`, giao thức `left: [] right: ["warp 183 55872 85536"]`; khôi phục entry (so bằng `cmp`) thì xanh.
- `bins/client/src/minimap.rs`: `display_map_name` thêm `五毒` → `Ngũ Độc`, khoá theo lá thư mục thật `五毒` (thư mục cha `五毒教` không dùng). Test `display_map_name_covers_loaded_tier1_maps` thêm ca `183` (`江南区/五毒教/五毒`), khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng tạm, script Python ngoài repo): tạo tài khoản + nhân vật `WuHero` (series 1, sex 0), đặt trong DB tạm `level=10, world=53, (51891,102620)` cạnh NPC id 1401 `五毒散人`; `talk` → `choose 0` → `choose 0`: server trả `skill 63 0 20 10`, `skill 65 0 20 20`, `warp 183 55872 85536`; DB `world=183, x=55872, y=85536, faction=五毒教, rev=(183,70)`.
- Ảnh: `out/shots/m2-wudu.png` (local, `out/` gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT`, `WuHero` lv10 đã vào Ngũ Độc, ở điểm đến) thấy cầu gỗ, đống sọ, trụ rắn, đá tối màu; minimap nhãn **`Ngũ Độc`**, toạ độ `558, 855`; terrain không vỡ; log client 0 dòng `missing sprite`, minimap jpg nạp `1984x1664`, pathfind nạp 1918 lưới vật cản.
- Cách chụp: màn hình đang khoá nên dùng hook offscreen tạm trong `bins/client/src/main.rs` (camera `RenderTarget::Image` 800×600 + `IsDefaultUiCamera`, `Screenshot::image`, bỏ điều kiện “có NPC trong tầm”, hẹn giờ theo đồng hồ thực vì vòng lặp offscreen chạy rất nhanh), rồi **khôi phục `main.rs` bằng `git checkout` (`cmp` với bản lưu khớp) — hook không nằm trong commit**.
- Ghi nhận ngoài phạm vi: log client có `WARN audio: no music configured for map 183` (chưa có nhạc cho world 183; không sửa trong lát này).

### Sửa HANDOFF

- `HANDOFF.md`: cấu trúc `data/server` 50 listed/46 có `.wor`/44 map nạp → **51/47/45** (theo boot thật), thêm `183 Ngũ Độc` vào danh sách map đã nạp; các câu mục 5 về world đích chưa nạp nay còn 115/131/154 (103 và 183 đã nạp, Thiếu Lâm và Ngũ Độc warp thật), thêm Ngũ Độc vào ghi chú tên Việt minimap và danh mục mục BAO_CAO. Số script Lua 869 = boot `lua files 869`, không đổi.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp: mọi nhóm `ok`, 0 failed (gameserver 130, giao thức 11, 92, 14, 10, 7, 2, 1).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Ngũ Độc/overlay/engine. Không nạp map phụ (`总寨`, `入门迷宫`, các trại…) và script NPC/trap bên trong Ngũ Độc (T2 sau); 1 ô client ngoài rect không trích. Commit **local-only, chưa push**.

## T2-2f — nạp world 154 (翠烟门 / Thúy Yên) cho NPC tuyển Thúy Yên ở Ba Lăng

- Vấn đề: script `巴陵_职能_翠烟花使.lua` (T2-1fix, kích hoạt thật ở T2-2c) gọi `NewWorld(154, 403, 1361)` + `SetRevPos(154,61)`, nhưng world 154 không có trong `WorldSet.ini` nên `warped=None`. Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ, tên Việt minimap và test. **Không phải sửa `MapList.ini`.**

### Đường dẫn world 154 (kiểm, không đoán)

- `data/server/settings/MapList.ini` và `data/client/settings/MapList.ini` (GBK): `154=西南南区\翠烟门\翠烟` (kèm `154_name=翠烟门`, `154_MapType=Tong`). `maplist.ini` thật của `server1/settings` và `Client_VLTK/settings` ghi đúng dòng này ⇒ repo khớp bản gốc.
- Đường dẫn **có thật** trong cả hai pak: `\maps\西南南区\翠烟门\翠烟.wor` (298 B ở `server1/pak/maps.pak` và `Client_VLTK/data/maps.pak`) và `\maps\西南南区\翠烟门\翠烟\v_<yyy>\<xxx>_Region_{S,C}.dat`; client có `\maps\西南南区\翠烟门\翠烟24.jpg` (minimap). Lá thư mục là **`翠烟`** (thư mục cha `翠烟门` là tên môn phái). Cùng thư mục còn `禁地迷宫` (map phụ, không nạp ở lát này).
- Hai `.wor` chỉ khác dòng `event=` (server `uworld`, client `翠烟门`) ⇒ mỗi phía dùng `.wor` của chính nó (như T2-2d). Cả hai cùng `rect=4,17,69,59` (66×43 = 2838 ô), không `IsInDoor` (ngoài trời).
- Trước lát này repo chưa có thư mục `西南南区` ở cả hai phía (`data/server/maps`, `data/client/maps`).

### Kê khai nguồn (chỉ đọc; tool `ext2` ngoài repo dựa trên `jx-pak`, như T2-2a/b/d/e)

Tái lập: crate cargo phụ `ext2` (phụ thuộc `crates/jx-pak` theo đường dẫn; lệnh `get <root> <package.ini> <vpath> <out>` và `scan <root> <package.ini> <base> Region_S|Region_C x0 y0 x1 y1 [out]`, tên đường dẫn mã hoá GBK + `file_name_to_id`), `base=\maps\西南南区\翠烟门\翠烟`. Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/西南南区/翠烟门/翠烟> ground`, rồi chỉ chép file **chưa có** trong repo (`cp -n`). Mọi trích xuất làm vào thư mục tạm trước, kê khai xong mới chép.

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak` | `data/server/maps/西南南区/翠烟门/翠烟.wor` | 1 | 298 B |
| Server Region_S | `server1/pak/maps.pak`, rect: pak có 1097/2838 ô | `.../翠烟门/翠烟/v_<y>/<x>_Region_S.dat` | 1097 | 2.375.165 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` | `data/client/maps/西南南区/翠烟门/翠烟.wor` | 1 | 298 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, rect: pak có 1249/2838 ô | `.../翠烟门/翠烟/v_<y>/<x>_Region_C.dat` | 1249 | 9.543.167 B |
| Client minimap | `\maps\西南南区\翠烟门\翠烟24.jpg` | `data/client/maps/西南南区/翠烟门/翠烟24.jpg` | 1 | 908.994 B |
| Client sprite | `pak-export ground`: 217 tên từ Region_C, 216 có trong pak (thiếu `\system\spr\RegionTileDefault.spr` như các lát trước) | `data/client/游戏资源/...` | 26 file **mới** (20 đã có và giống hệt; 170 đã có nhưng khác → giữ bản repo, không ghi đè) | 5.776.703 B |
| **Tổng** | | | **2375 file** (+ `WorldSet.ini` sửa, 0 `MapList.ini`) | **18.604.625 B ≈ 18,6 MB** (server 1098 file/2.375.463 B, client 1251 file/10.452.459 B, sprite 26 file/5.776.703 B) |

- Dưới ngưỡng ~3000 file (trong khoảng 230 file Thiên Nhẫn đến 3144 file Ngũ Độc), không cần dừng ở bước kê khai.
- Quét viền rộng (0,0..130,130): server đúng 1097 ô (**0 ngoài rect**); client 1253 ô tức **4 ô ngoài rect** (38.517 B). Không trích (ngoài rect `.wor`; server không có ô tương ứng).
- Điểm đến `NewWorld(154, 403, 1361)` → `(12896, 43552)`, Region `(25, 42)`: có `v_042/025_Region_S.dat` (2311 B) và `v_042/025_Region_C.dat` (9490 B) trong dữ liệu trích. Ô đi được: xác nhận bằng `jx_data::is_blocked` trong test ma trận.

### WorldSet / boot

- `data/server/maps/WorldSet.ini`: thêm `World51=154` (slot 51 ngay sau `World50=183`, CRLF + dòng trống cuối giữ nguyên), `Count=52` (diff đúng 2 dòng thêm, 1 dòng `Count` đổi).
- Boot thật (`JX_DB_PATH` file tạm, cổng 0): `worlds 52 listed, 48 loaded`; `ok  world 154  slot 51  2838 regions  indoor=false  西南南区\翠烟门\翠烟`; map nạp `world 154  1097 cells  1341 npcs`; `loaded 46 maps, 15929 cells, 16577 npcs` (14832 + 1097 = 15929 khớp); `lua files 869`. 48 = 52 trừ 4 world thiếu `.wor` (63, 64, 88, 89); 46 map nạp thật (trước 45). Số đọc từ log boot thật, không cộng nhẩm.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 52 slot, 48 loaded, thêm khẳng định world 154 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: Thúy Yên `repo_loaded: true`: `go()` thật trên dữ liệu repo ⇒ `warped == Some((154, 403*32, 1361*32))` = `(154, 12896, 43552)`, người chơi ở đó, Region_S đích `(25,42)` tồn tại và ô đích đi được; vẫn kiểm phái 翠烟门/chiêu 99,102/camp 3/rank 31/rev (154,61)/số thông báo, `go` lặp không nhân đôi. Các phái chưa nạp (Côn Lôn world 131, Cái Bang world 115) giữ `warped=None` + “Bản đồ N chưa được tải”.
- `tests/protocol_persistence.rs::baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp` (binary gameserver thật qua TCP): thêm nhân vật `Cui` (hệ Thủy, series 2, lv10) tìm NPC `翠烟花使` thật trong world 53 (id từ lệnh `npcs`, không tự insert), `talk` → `choose 0` đến khi vào phái: đúng một dòng `warp 154 12896 43552`; DB tạm sau `logout` có `world=154, x=12896, y=43552, faction=翠烟门, rev_world=154, rev_index=61`. Thiếu Lâm/Ngũ Độc giữ nguyên; Cái Bang vẫn không có `warp`.
- Fail-trước: tạm khôi phục `WorldSet.ini` về bản HEAD (51 slot, không có world 154; dữ liệu map giữ nguyên) thì cả ba test rớt: boot `left: 51, right: 52`, ma trận `翠烟门: world 154 missing from WorldSet`, giao thức `left: [] right: ["warp 154 12896 43552"]`; khôi phục entry (`cmp` với bản lưu khớp) thì xanh.
- `bins/client/src/minimap.rs`: `display_map_name` thêm `翠烟` → `Thúy Yên`, khoá theo lá thư mục thật `翠烟` (thư mục cha `翠烟门` không dùng; không trùng lá với map đã nạp khác). Chọn `Thúy Yên` (không thêm “Môn”) cho nhất quán với `Thiếu Lâm`/`Nga Mi`/`Ngũ Độc`. Test `display_map_name_covers_loaded_tier1_maps` thêm ca `154` (`西南南区/翠烟门/翠烟`), khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng 0, script Python ngoài repo): tạo tài khoản + nhân vật `CuiHero` (series 2, sex 1), đặt trong DB tạm `level=10, world=53, (50608,102481)` cạnh NPC id 1414 `翠烟花使`; `talk` → `choose 0` → `choose 0`: server trả `skill 99 0 20 10`, `skill 102 0 20 20`, `warp 154 12896 43552`; DB `world=154, x=12896, y=43552, faction=翠烟门, rev=(154,61), level=10`.
- Ảnh: `out/shots/m2-cuiyan.png` (local, `out/` gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT` tới server tạm trên, nhân vật `CuiHero` đã vào Thúy Yên, đứng ở điểm đến) thấy đường lát đá xanh/xám, đá lớn, cây hoa đào, tượng ngựa đá, NPC `丰竹`; minimap nhãn **`Thúy Yên`**, toạ độ `128, 435`; terrain không vỡ hình; log client 0 dòng `missing sprite`, minimap jpg nạp `2112x1376`, pathfind nạp 1249 lưới vật cản.
- Cách chụp: lần này màn hình không khoá nên `JX_SHOT` mặc định chụp được trực tiếp (có NPC trong tầm); **không cần hook offscreen, `main.rs` không bị sửa**.
- Ghi nhận ngoài phạm vi: log client có `WARN audio: no music configured for map 154` (chưa có nhạc cho world 154; không sửa trong lát này).

### Sửa HANDOFF

- `HANDOFF.md`: cấu trúc `data/server` 51 listed/47 có `.wor`/45 map nạp → **52/48/46** (theo boot thật), thêm `154 Thúy Yên` vào danh sách map đã nạp; các câu mục 5 về world đích chưa nạp nay còn 115/131 (103, 154, 183 đã nạp, Thiếu Lâm/Ngũ Độc/Thúy Yên warp thật), thêm Thúy Yên vào ghi chú tên Việt minimap và danh mục mục BAO_CAO. Số script Lua 869 = boot `lua files 869`, không đổi.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (gameserver 130, giao thức 11, 92, 14, 10, 7, 2, 1).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Thúy Yên/overlay/engine. Không nạp map phụ `禁地迷宫` và script NPC/trap bên trong Thúy Yên; 4 ô client ngoài rect không trích. Commit **local-only, chưa push**.


## T2-2g — nạp world 131 (昆仑派 / Côn Lôn) cho NPC tuyển Côn Lôn ở Ba Lăng

- Vấn đề: script `巴陵_职能_昆仑护法.lua` (T2-1fix, kích hoạt thật ở T2-2c) gọi `NewWorld(131, 1582, 3175)` + `SetRevPos(131,57)`, chiêu 169 và 179, hệ Thổ (series 4), rank 19/camp 3; world 131 không có trong `WorldSet.ini` nên `warped=None`. Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ, tên Việt minimap và test. **Không phải sửa `MapList.ini`.**

### Đường dẫn world 131 (kiểm, không đoán)

- `data/server/settings/MapList.ini` và `data/client/settings/MapList.ini` (GBK): `131=西北北区\昆仑派\昆仑派` (kèm `131_MapType=Tong`). `maplist.ini` thật của `server1/settings` và `Client_VLTK/settings` ghi đúng dòng này ⇒ repo khớp bản gốc.
- Đường dẫn **có thật** trong cả hai pak: `\maps\西北北区\昆仑派\昆仑派.wor` (server 248 B ở `server1/pak/maps.pak`, client 246 B ở `Client_VLTK/data/maps.pak`) và `\maps\西北北区\昆仑派\昆仑派\v_<yyy>\<xxx>_Region_{S,C}.dat`; client có `\maps\西北北区\昆仑派\昆仑派24.jpg` (minimap). Lá thư mục là **`昆仑派`** (trùng tên thư mục cha, cũng là tên phái).
- Hai `.wor` chỉ khác dòng `event=` (server `武当派` như bản gốc, client `昆仑派`) và dòng cuối thiếu xuống dòng ở bản client ⇒ mỗi phía dùng `.wor` của chính nó (như T2-2d/e/f). Cả hai cùng `rect=83,92,123,115` (41×24 = 984 ô), không `IsInDoor` (ngoài trời), thời tiết `MiddleRain`/`Sprinkle`.
- Trước lát này repo chưa có thư mục `西北北区` ở cả hai phía (`data/server/maps`, `data/client/maps`; client chỉ có `西北南区`).

### Kê khai nguồn (chỉ đọc; tool `ext2` ngoài repo dựa trên `jx-pak`, như T2-2a/b/d/e/f)

Tái lập: crate cargo phụ `ext2` (phụ thuộc `crates/jx-pak` theo đường dẫn; lệnh `get <root> <đường dẫn package.ini> <vpath> <out>` và `scan <root> <đường dẫn package.ini> <base> Region_S|Region_C x0 y0 x1 y1 [out]`, tên đường dẫn mã hoá GBK + `file_name_to_id`), `base=\maps\西北北区\昆仑派\昆仑派`. Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/西北北区/昆仑派/昆仑派> ground`, rồi chỉ chép file **chưa có** trong repo (`cp -n`). Mọi trích xuất làm vào thư mục tạm trước, kê khai xong mới chép (ở lát này kê khai đã xong trước khi chép: 984 ô, dưới ngưỡng).

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak` | `data/server/maps/西北北区/昆仑派/昆仑派.wor` | 1 | 248 B |
| Server Region_S | `server1/pak/maps.pak`, rect: pak có 496/984 ô | `.../昆仑派/昆仑派/v_<y>/<x>_Region_S.dat` | 496 | 1.080.662 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` | `data/client/maps/西北北区/昆仑派/昆仑派.wor` | 1 | 246 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, rect: pak có 687/984 ô | `.../昆仑派/昆仑派/v_<y>/<x>_Region_C.dat` | 687 | 4.340.967 B |
| Client minimap | `\maps\西北北区\昆仑派\昆仑派24.jpg` | `data/client/maps/西北北区/昆仑派/昆仑派24.jpg` | 1 | 311.074 B |
| Client sprite | `pak-export ground`: 161 tên từ Region_C, 160 có trong pak (thiếu `\system\spr\RegionTileDefault.spr` như các lát trước) | `data/client/游戏资源/...` | 27 file **mới** (21 đã có và giống hệt; 112 đã có nhưng khác → giữ bản repo, không ghi đè) | 4.315.576 B |
| **Tổng** | | | **1213 file** (+ `WorldSet.ini` sửa, 0 `MapList.ini`) | **10.048.773 B ≈ 10,0 MB** (server 497 file/1.080.910 B, client 689 file/4.652.287 B, sprite 27 file/4.315.576 B) |

- Nhỏ hơn mọi map ngoài trời đã nạp (Ngũ Độc 3144 file/42 MB, Thiếu Lâm 2363/19 MB), không cần dừng ở bước kê khai.
- Quét viền rộng (0,0..150,150): server 502 ô tức **6 ô ngoài rect** (đều 2100 B, tổng 12.600 B; 5 ô nằm ở hàng `v_116` cột 115..119, ngay dưới rect); client 695 ô tức **8 ô ngoài rect** (1.019.253 B). Không trích (ngoài rect `.wor`).
- Điểm đến `NewWorld(131, 1582, 3175)` → `(50624, 101600)`, Region `(98, 99)`: có `v_099/098_Region_S.dat` (2223 B) và `v_099/098_Region_C.dat` (10.774 B) trong dữ liệu trích. Ô đi được: xác nhận bằng `jx_data::is_blocked` trong test ma trận.

### WorldSet / boot

- `data/server/maps/WorldSet.ini`: thêm `World52=131` (slot 52 ngay sau `World51=154`, CRLF + dòng trống cuối giữ nguyên), `Count=53` (diff đúng 2 dòng thêm, 1 dòng `Count` đổi). Slot hiện tại tự kiểm: cuối file đúng `World51=154` trước khi thêm.
- Boot thật (`JX_DB_PATH` file tạm, cổng 0): `worlds 53 listed, 49 loaded`; `ok  world 131  slot 52  984 regions  indoor=false  西北北区\昆仑派\昆仑派`; map nạp `world 131  496 cells  571 npcs`; `loaded 47 maps, 16425 cells, 17148 npcs` (15929 + 496 = 16425 khớp); `lua files 869`. 49 = 53 trừ 4 world thiếu `.wor` (63, 64, 88, 89); 47 map nạp thật (trước 46). Số đọc từ log boot thật, không cộng nhẩm.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 53 slot, 49 loaded, thêm khẳng định world 131 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: Côn Lôn `repo_loaded: true`: `go()` thật trên dữ liệu repo ⇒ `warped == Some((131, 1582*32, 3175*32))` = `(131, 50624, 101600)`, người chơi ở đó, Region_S đích `(98, 99)` tồn tại và ô đích đi được; vẫn kiểm phái 昆仑派/chiêu 169,179/camp 3/rank 19/rev (131,57)/số thông báo, `go` lặp không nhân đôi. Cái Bang (world 115) giữ `warped=None` + “Bản đồ 115 chưa được tải”.
- `tests/protocol_persistence.rs::baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp` (binary gameserver thật qua TCP): thêm nhân vật `Kun` (hệ Thổ, series 4, lv10) tìm NPC `昆仑护法` thật trong world 53 (id từ lệnh `npcs`, không tự insert), `talk` → `choose 0` đến khi vào phái: đúng một dòng `warp 131 50624 101600`; DB tạm sau `logout` có `world=131, x=50624, y=101600, faction=昆仑派, rev_world=131, rev_index=57`. Thiếu Lâm/Ngũ Độc/Thúy Yên giữ nguyên; Cái Bang vẫn không có `warp`.
- Fail-trước: tạm dùng `WorldSet.ini` bản HEAD (52 slot, không có world 131; dữ liệu map giữ nguyên) thì cả ba test rớt: boot `left: 52, right: 53`, ma trận `昆仑派: world 131 missing from WorldSet`, giao thức `left: [] right: ["warp 131 50624 101600"]`; khôi phục entry (`cmp` với bản lưu khớp) thì xanh.
- `bins/client/src/minimap.rs`: `display_map_name` thêm `昆仑派` → `Côn Lôn`, khoá theo lá thư mục thật `昆仑派` (không trùng lá với map đã nạp khác; lá trùng tên thư mục cha/phái vì dữ liệu gốc đặt vậy). Chọn `Côn Lôn` (không thêm “Phái”) cho nhất quán với `Thiếu Lâm`/`Nga Mi`/`Ngũ Độc`/`Thúy Yên`. Test `display_map_name_covers_loaded_tier1_maps` thêm ca `131` (`西北北区/昆仑派/昆仑派`), khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng 0, script Python ngoài repo): tạo tài khoản + nhân vật `KunHero` (series 4, sex 1), đặt trong DB tạm `level=10, world=53, (50439,100656)` cạnh NPC id 494 `昆仑护法`; `talk` → `choose 0`: server trả `skill 169 0 20 10`, `skill 179 0 20 40`, `warp 131 50624 101600`; DB `world=131, x=50624, y=101600, faction=昆仑派, rev=(131,57), level=10`.
- Ảnh: `out/shots/m2-kunlun.png` (local, `out/` gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT` tới server tạm trên, nhân vật `KunHero` đã vào Côn Lôn, đứng ở điểm đến) thấy nền lát đá xám, cờ hiệu, tượng ngựa đá, cột đá, cỏ và cây thu, một NPC đứng cạnh; minimap nhãn **`Côn Lôn`**, toạ độ `506, 1016`; terrain không vỡ hình; log client 0 dòng `missing sprite`, minimap jpg nạp `1312x768`, pathfind nạp 687 lưới vật cản.
- Cách chụp: màn hình không khoá nên `JX_SHOT` chụp trực tiếp, **không cần hook offscreen, `main.rs` của client không bị sửa**.
- Ghi nhận ngoài phạm vi: (1) log client `WARN audio: no music configured for map 131` (chưa có nhạc cho world 131); (2) lần chạy client đầu tiên panic một lần `Entity despawned` trong command Bevy ngay sau khi nạp map (không có ảnh), hai lần chạy lại liên tiếp cùng server/DB đều chụp được, 0 panic — không tái lập được, chưa điều tra trong lát này.

### Sửa HANDOFF

- `HANDOFF.md`: cấu trúc `data/server` 52 listed/48 có `.wor`/46 map nạp → **53/49/47** (theo boot thật), thêm `131 Côn Lôn` vào danh sách map đã nạp; các câu mục 5 về world đích chưa nạp nay chỉ còn 115 (131 đã nạp, Côn Lôn warp thật), thêm Côn Lôn vào ghi chú tên Việt minimap và danh mục mục BAO_CAO. Số script Lua 869 = boot `lua files 869`, không đổi.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (client 92, gameserver 130, giao thức 11, 7, 2, 1, 14, 10).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Côn Lôn/overlay/engine. Không nạp script NPC/trap bên trong Côn Lôn; 6 ô server + 8 ô client ngoài rect không trích. Commit **local-only, chưa push**.


## T2-2h — nạp world 115 (丐帮 / Cái Bang) cho NPC tuyển Cái Bang ở Ba Lăng

- Vấn đề: script `巴陵_职能_丐帮弟子.lua` (T2-1fix, kích hoạt thật ở T2-2c) gọi `NewWorld(115, 1501, 3672)` + `SetRevPos(115,53)`, chiêu 122 và 119, hệ Hỏa (series 3), rank 37/camp 1; world 115 không có trong `WorldSet.ini` nên `warped=None`. Đây là map đích cuối cùng trong nhóm 9 phái tuyển ở Ba Lăng: sau lát này mọi phái (trừ Đường Môn có từ trước) đều warp thật. Không sửa script/overlay/engine; chỉ thêm dữ liệu bản đồ, tên Việt minimap và test. **Không phải sửa `MapList.ini`.**

### Đường dẫn world 115 (kiểm, không đoán)

- `data/server/settings/MapList.ini` và `data/client/settings/MapList.ini` (GBK): `115=中原南区\丐帮\丐帮` (kèm `115_MapType=Tong`, `115_MapPos=528,263`, tên `Cái Bang`). `maplist.ini` thật của `server1/settings` và `Client_VLTK/settings` ghi đúng dòng này ⇒ repo khớp bản gốc, MapList giữ nguyên.
- Đường dẫn **có thật** trong cả hai pak: `\maps\中原南区\丐帮\丐帮.wor` (127 B ở cả `server1/pak/maps.pak` và `Client_VLTK/data/maps.pak`) và `\maps\中原南区\丐帮\丐帮\v_<yyy>\<xxx>_Region_{S,C}.dat`; client có `\maps\中原南区\丐帮\丐帮24.jpg` (minimap 394.021 B, client nạp `1056x1376`). Lá thư mục là **`丐帮`** (trùng tên thư mục cha), không trùng lá với map đã nạp khác (`中原南区` chỉ có 伏牛山/扬州/武当派/稻香村/蜀冈山/襄阳 trước đó).
- Hai `.wor` **giống hệt nhau** (event=`丐帮`), `rect=79,85,110,126` (32×42 = 1344 ô), không `IsInDoor` (ngoài trời).
- Trước lát này `data/server/maps/中原南区` và `data/client/maps/中原南区` chưa có thư mục `丐帮`.

### Kê khai nguồn (chỉ đọc; tool `ext2` ngoài repo dựa trên `jx-pak`, như các lát T2-2a..g)

Tái lập: crate cargo phụ `ext2` (phụ thuộc `crates/jx-pak` theo đường dẫn; lệnh `get <root> <root>/package.ini <vpath> <out>` và `scan <root> <root>/package.ini <base> Region_S|Region_C x0 y0 x1 y1 [out]`, tên đường dẫn mã hoá GBK + `file_name_to_id`), `base=\maps\中原南区\丐帮\丐帮`. Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/中原南区/丐帮/丐帮> ground`, rồi chỉ chép file **chưa có** trong repo (`cp -n`). Mọi trích xuất làm vào thư mục tạm trước (kê khai: 1344 ô, nhỏ hơn mọi map ngoài trời lớn đã nạp ⇒ không cần dừng).

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server1/pak/maps.pak` | `data/server/maps/中原南区/丐帮/丐帮.wor` | 1 | 127 B |
| Server Region_S | `server1/pak/maps.pak`, rect: pak có 660/1344 ô | `.../丐帮/丐帮/v_<y>/<x>_Region_S.dat` | 660 | 1.386.992 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` | `data/client/maps/中原南区/丐帮/丐帮.wor` | 1 | 127 B |
| Client Region_C | `Client_VLTK/data/maps.pak`, rect: pak có 784/1344 ô | `.../丐帮/丐帮/v_<y>/<x>_Region_C.dat` | 784 | 5.486.752 B |
| Client minimap | `\maps\中原南区\丐帮\丐帮24.jpg` | `data/client/maps/中原南区/丐帮/丐帮24.jpg` | 1 | 394.021 B |
| Client sprite | `pak-export ground`: 142 tên từ Region_C, 141 có trong pak (thiếu `\system\spr\RegionTileDefault.spr` như các lát trước) | `data/client/游戏资源/...` | 9 file **mới** (15 đã có và giống hệt; 117 đã có nhưng khác → giữ bản repo, không ghi đè) | 771.528 B |
| **Tổng** | | | **1456 file** (+ `WorldSet.ini` sửa, 0 `MapList.ini`) | **8.039.547 B ≈ 8,0 MB** (server 661 file/1.387.119 B, client 786 file/5.880.900 B, sprite 9 file/771.528 B) |

- 9 sprite mới: `黄水_黄稀.spr`, `黄水.spr` (địa hình), 4 tượng quan văn võ (`武官/01ah,01bh,02ah,03ah.spr`), 3 sprite nhà Cái Bang (`门派/丐帮/室外/房屋/...`: `house140house140a`, `破房1左`, `草系3`).
- Quét viền rộng (0,0..150,150): server 661 ô tức **1 ô ngoài rect** (`v_117/117_Region_S.dat`, 2.417 B, cột 117 > 110); client 785 ô tức **1 ô ngoài rect** (12.772 B). Không trích (ngoài rect `.wor`).
- Điểm đến `NewWorld(115, 1501, 3672)` → `(48032, 117504)`, Region `(93, 114)`: có `v_114/093_Region_S.dat` (2183 B) và `v_114/093_Region_C.dat` (14.849 B). Ô đi được: xác nhận bằng `jx_data::is_blocked` trong test ma trận.

### WorldSet / boot

- `data/server/maps/WorldSet.ini`: thêm `World53=115` (slot 53 ngay sau `World52=131`, CRLF + dòng trống cuối giữ nguyên), `Count=54`. Slot hiện tại tự kiểm: cuối file đúng `World52=131` trước khi thêm.
- Boot thật (`JX_DB_PATH` file tạm, cổng 0): `worlds 54 listed, 50 loaded`; `ok  world 115  slot 53  1344 regions  indoor=false  中原南区\丐帮\丐帮`; map nạp `world 115  660 cells  267 npcs`; `loaded 48 maps, 17085 cells, 17415 npcs` (16425 + 660 = 17085, 17148 + 267 = 17415 khớp); `lua files 869`. 50 = 54 trừ 4 world thiếu `.wor` (63, 64, 88, 89); 48 map nạp thật (trước 47). Số đọc từ log boot thật, không cộng nhẩm.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 54 slot, 50 loaded, thêm khẳng định world 115 `Loaded`.
- `lua_vm::tests::baling_faction_recruiters_matrix_gate_join_skills_and_warp`: Cái Bang `repo_loaded: true`: `go()` thật trên dữ liệu repo ⇒ `warped == Some((115, 1501*32, 3672*32))` = `(115, 48032, 117504)`, người chơi ở đó, Region_S đích `(93, 114)` tồn tại và ô đích đi được; vẫn kiểm phái 丐帮/chiêu 122,119/camp 1/rank 37/rev (115,53)/số thông báo, `go` lặp không nhân đôi. Tại commit T2-2h hai ca Võ Đang (world 81) và Thiên Vương (world 59) còn `repo_loaded: false` (verifier T2-2h phát hiện); hai cờ này được đổi sang `true` ở commit T2-3 (xem mục T2-3), nên **từ commit T2-3** cả 9 ca của ma trận đều `repo_loaded: true` (kiểm bằng `grep -c "repo_loaded: true"` = 9 trong `lua_vm.rs` struct literal, không còn `repo_loaded: false`).
- `tests/protocol_persistence.rs::baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp` (binary gameserver thật qua TCP): nhân vật `Gai` (hệ Hỏa, series 3, lv10) tìm NPC `丐帮弟子` thật trong world 53 (id từ lệnh `npcs`, không tự insert), `talk` → `choose 0` đến khi vào phái: đúng một dòng `warp 115 48032 117504`; DB tạm sau `logout` có `world=115, x=48032, y=117504, faction=丐帮, rev_world=115, rev_index=53`. Mọi ca khác giữ nguyên; trước đây ca `Gai` khẳng định không có `warp`, nay không còn ca nào “không warp”.
- Fail-trước: tạm dùng `WorldSet.ini` bản HEAD (53 slot, không có world 115; dữ liệu map giữ nguyên) thì cả ba test rớt: boot `left: 53, right: 54`, ma trận `丐帮: world 115 missing from WorldSet`, giao thức `left: [] right: ["warp 115 48032 117504"]`; khôi phục entry (`cmp` với bản lưu khớp) thì xanh.
- `bins/client/src/minimap.rs`: `display_map_name` thêm `丐帮` → `Cái Bang`, khoá theo lá thư mục thật `丐帮` (không trùng lá với map đã nạp khác; lá trùng tên thư mục cha/phái vì dữ liệu gốc đặt vậy). Test `display_map_name_covers_loaded_tier1_maps` thêm ca `115` (`中原南区/丐帮/丐帮`), khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng 0, script Python ngoài repo): tạo tài khoản + nhân vật `GaiHero` (series 3, sex 1), đặt trong DB tạm `level=10, world=53, (51214,99970)` cạnh NPC id 370 `丐帮弟子`; `talk` → `choose 0`: server trả `skill 122 0 20 30`, `skill 119 0 20 20`, `warp 115 48032 117504`; DB `world=115, x=48032, y=117504, faction=丐帮, rev=(115,53), level=10`.
- Ảnh: `out/shots/m2-gaibang.png` (local, `out/` gitignore, 800×600): client thật (`JX_AUTOLOGIN` + `JX_SHOT` tới server tạm trên, nhân vật `GaiHero` đã vào Cái Bang, đứng ở điểm đến) thấy nền cỏ/đất, cây khô, thùng gỗ chất đống, bao rơm, hàng rào gỗ, lửa trại; minimap nhãn **`Cái Bang`**, toạ độ `480, 1175`; terrain không vỡ hình; log client 0 dòng `missing sprite`, 0 panic, minimap jpg nạp `1056x1376`, pathfind nạp 784 lưới vật cản.
- Cách chụp: màn hình không khoá nên `JX_SHOT` chụp trực tiếp, **không cần hook offscreen, `main.rs` của client không bị sửa**.
- Ghi nhận ngoài phạm vi: log client `WARN audio: no music configured for map 115` (chưa có nhạc cho world 115, như 131).

### Sửa HANDOFF

- `HANDOFF.md`: cấu trúc `data/server` 53 listed/49 có `.wor`/47 map nạp → **54/50/48** (theo boot thật), thêm `115 Cái Bang` vào danh sách map đã nạp; các câu mục 5 không còn nói world 115 chưa nạp (toàn bộ 9 phái Ba Lăng trừ Đường Môn warp thật), thêm Cái Bang vào ghi chú tên Việt minimap và danh mục mục BAO_CAO.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (client 92, gameserver 130, giao thức 11, 7, 2, 1, 14, 10).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script tuyển Cái Bang/overlay/engine. Không nạp script NPC/trap bên trong Cái Bang; 1 ô server + 1 ô client ngoài rect không trích. Commit **local-only, chưa push**.


## T2-3a — trainer học chiêu theo cấp ở map nhà (phương án A) cho 6 phái; 3 phái + phần Nga Mi chờ T2-3b

### Quyết định và lệch so với quest gốc

- Cơ chế gốc ở `server1` là quest: mỗi phái có NPC quest cấp 10→20 gọi `add_xx(20)` và NPC quest cấp 20 gọi `add_xx(30)` (hàm trong `script/global/skills_table.lua`, repo không có file này), kèm vật phẩm/obj/quái chưa có ở engine (event item khoá theo chuỗi tên, chưa có lệnh chạy script obj, thiếu `GetItemCount`/`AddNote`/`Describe`/`GetBit`). Orchestrator chọn **phương án A**: trainer dạy chiêu **theo cấp** kiểu M2.4 Đường Môn (bảng `{id, ReqLevel, tên}`, `HaveMagic` chống trùng), thay vì port quest. Đây là **lệch có chủ ý so với quest gốc**; server1 dạy một số chiêu Req≤20 muộn hơn qua quest tầng 30+ (chiêu đã dạy ở quest muộn theo `skills_table.lua`: Thiếu Lâm 11 (tầng 60); Thiên Vương 31 (40), 32 (70), 33 (30); Ngũ Độc 64 (40), 66 (30); Nga Mi 82 (40); Thúy Yên 100 (50); Thiên Nhẫn 137 (30), 138/140 (40); Võ Đang 157 (60); Côn Lôn 172/173 (40), 174 (30), 175 (50)), còn các id sau **không có trong bảng `skills_table.lua` nào của server1** (chỉ có trong `Skills.txt`): Thiếu Lâm 3/5/7/9/12/13, Ngũ Độc 61, Nga Mi 81/83/84, Thúy Yên 96/101/103/104, Cái Bang 117/118/120/121, Thiên Nhẫn 134/139, Võ Đang 154/156, Côn Lôn 170. Lệch này được chấp nhận theo tiền lệ Đường Môn (47/48 học ở lv20). Ghi nhận: tên server1 đánh dấu `(##)` cho 5, 7 (Thiếu Lâm), 61 (Ngũ Độc), 96 (Thúy Yên), 154 (Võ Đang) — nhưng quy tắc đã chốt dùng `Skills.txt` của repo nên chúng vẫn thuộc tập đích.
- Quy tắc thuộc phái (từ dữ liệu `Skills.txt`, cột `CharClass` không dùng được vì nó là loại vũ khí/nhóm, không phải phái): các phái nằm ở **dải id liên tục** và tên chiêu mang tên phái — Thiếu Lâm 3–21, Thiên Vương 23–42, Đường Môn 43–59, Ngũ Độc 60–76, Nga Mi 77–94, Thúy Yên 95–114, Cái Bang 115–130, Thiên Nhẫn 131–150, Võ Đang 151–166, Côn Lôn 167–184. Tập đích = id trong dải có `ReqLevel ≤ 20`, **bỏ**: chiêu có tên chứa `取消` (25, 27, 28, 78, 98, 133), id 94 (慈航普渡 trùng tên với 93, ReqLevel 0, không phải chiêu học), id 22 (金波, trung lập, ngoài dải), bản `子弹/伤害/npc` (id ≥ 185, không thuộc dải). Ghi nhận ở T2-3a: `49` (地焰机关, Req 20, thuộc dải) và `53` (Req 0, đòn cơ bản, bị loại) không nằm trong tập M2.4 (43–48); **49 đã được bổ sung ở T2-3a-fix** (xem mục cuối), 53 vẫn không dạy.
- Ngoại lệ giữ nguyên: Thiên Vương 31 (Req 20) vẫn dạy sớm ở lv10 qua nhập môn (T2-1); không thu hồi. Chiêu nhập môn Req>20 (Thiếu Lâm 14 Req30, Cái Bang 122 Req30, Côn Lôn 179 Req40) giữ như T2-1fix, không thu hồi.

### Script đã viết (đường dẫn mà NPC instance trong `Region_S` trỏ tới — kiểm bằng quét chuỗi đường dẫn GBK trong file `Region_S.dat` của từng map nạp, mỗi trainer đúng 1 instance, `kind == 3`)

| Phái | World (map) | Script | Trainer | Tình trạng file |
|---|---|---|---|---|
| 天王帮 Thiên Vương | 60 (前殿) | `\script\两湖区\天王帮\前殿\npc\twnpc02\twnpc02.lua` | 王佐 (Vương Tá) | **sửa** file repo (GB18030, CRLF): bản cũ chỉ `main` gọi `Include("twnpc02_Default.lua"/"..._UTask_10.lua"/"..._UTask_15.lua")` mà các file con **không có trong repo** (hàm quest gọi sẽ lỗi) nên không còn nhánh dùng được để giữ; viết lại nhánh học chiêu + lời chào, giữ GB18030 |
| 武当派 Võ Đang | 84 (紫霄大殿) | `\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua` | 道一真人 (Đạo Nhất Chân Nhân) | **sửa** (như trên, `Include` 5 file con `wdnpc02_*` không có) |
| 天忍教 Thiên Nhẫn | 49 (天忍教室内3) | `\script\中原北区\天忍教\天忍教室内3\npc\trnpc02\trnpc02.lua` | 火堂堂主 (Hỏa Đường Đường Chủ) | **mới** (server1-only; UTF-8+BOM, CRLF) |
| 昆仑派 Côn Lôn | 131 (昆仑派) | `\script\西北北区\昆仑派\昆仑派\npc\路人_小寒.lua` | 小寒 (Tiểu Hàn, nha hoàn) | **mới** |
| 丐帮 Cái Bang | 115 (丐帮) | `\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua` | 何人我 (Hà Nhân Ngã, bang chủ) | **mới** |
| 峨嵋派 Nga Mi | 13 (峨嵋派) | `\script\西南北区\峨嵋派\峨嵋派\npc\emnpc09\emnpc09.lua` | 穆云慈 (Mục Vân Từ) | **mới**, chỉ dạy 82 (xem dưới) |

Cấu trúc mỗi script (không comment): `main()` → nếu `GetFaction()` đúng tên Hán của phái thì `LearnSkills()` rồi `Say(lời trainer, 0)`; ngược lại chỉ `Say(lời xã giao, 0)` (người phái khác, người chưa có phái không được học gì). `LearnSkills()`: bảng `{id, ReqLevel, tên Hán}`; với mỗi dòng nếu `GetLevel() >= ReqLevel` và `HaveMagic(id) == -1` thì `AddMagic(id)` (cấp 0, dùng điểm chiêu qua `addskill` như Đường Môn) và `Msg2Player("学会<phái>技能："..tên)`. **Không sửa engine**: chỉ dùng hàm đã cài (`GetFaction`, `GetLevel`, `HaveMagic`, `AddMagic`, `Msg2Player`, `Say`); không dùng `nt_*`. Không đụng 5 script tuyển ở Ba Lăng, không đụng script Đường Môn, không đụng dữ liệu map/NPC instance. Không chèn NPC vào `Region_S`.

Việt hoá: `data/vi/overlay.tsv` thêm **59** mục (400 → **459** mục; 6 tiền tố `学会<phái>技能：`, 12 câu trainer, 41 tên chiêu bằng Hán-Việt theo tên TCVN3 của `server1/settings/skills.txt` giải bằng bảng T3; riêng `丐帮拳法` dùng "Quyền Pháp" theo chữ Hán của repo và `迅雷咒` dùng "Tấn Lôi Chú" vì tên server1 cho id 172 khác chữ Hán). Mọi khoá xuất hiện nguyên văn trong script (test `real_overlay_and_keys_in_repository_scripts` xanh). Số script Lua: 869 → **873** (4 file mới; kiểm `find` và boot).

### Bảng chiêu Req≤20 theo phái → đường học

Ký hiệu: **NM** = nhập môn ở Ba Lăng (T2-1/T2-1fix, không đổi); **TR** = trainer ở map nhà (T2-3a); **chờ T2-3b** = chưa có đường học (không bịa vị trí NPC).

| Phái | Chiêu Req≤20 (id/Req) | Đường học |
|---|---|---|
| Thiên Vương | 29/10, 30/10, 31/20 | NM (31 dạy sớm ở lv10, ngoại lệ T2-1); TR cũng chống trùng |
| | 23/10, 24/10, 26/10 | TR 王佐 (world 60), từ lv10 |
| | 32/20, 33/20 | TR 王佐, từ lv20 |
| Võ Đang | 153/10 | NM |
| | 151/10, 152/10, 154/10 | TR 道一真人 (world 84), từ lv10 |
| | 155/20, 156/20, 157/20 | TR, từ lv20 |
| Thiên Nhẫn | 135/10 | NM |
| | 131/10, 132/10, 134/10, 136/10, 137/10 | TR 火堂堂主 (world 49), từ lv10 |
| | 138/20, 139/20, 140/20 | TR, từ lv20 |
| Côn Lôn | 169/10 | NM (cùng 179/40, dạy sớm ở NM) |
| | 167/10, 168/10, 170/10, 171/10 | TR 小寒 (world 131), từ lv10 |
| | 172/20, 173/20, 174/20, 175/20 | TR, từ lv20 |
| Cái Bang | 119/20 | NM (cùng 122/30, dạy sớm ở NM) |
| | 115/10, 116/10, 117/10, 118/10 | TR 何人我 (world 115), từ lv10 |
| | 120/20, 121/20 | TR, từ lv20 |
| Nga Mi | 80/10 | NM |
| | 82/20 | TR 穆云慈 (world 13), từ lv20 |
| | 77/10, 79/10, 81/10, 83/20, 84/20 | **chờ T2-3b** |
| Thiếu Lâm | 10/10 | NM (cùng 14/30) |
| | 3, 4, 5, 6, 7, 8, 9 (đều /10), 11/20, 12/20, 13/20 | **chờ T2-3b** |
| Ngũ Độc | 63/10, 65/20 | NM |
| | 60, 61, 62, 64 (đều /10), 66/20, 67/20 | **chờ T2-3b** |
| Thúy Yên | 99/10, 102/20 | NM |
| | 95, 96, 97, 100, 101 (đều /10), 103/20, 104/20 | **chờ T2-3b** |
| Đường Môn | 43–46/10, 47–48/20 | NM/đệ tử Ba Lăng (M2.4, không đổi) |
| | 49/20 | đệ tử Ba Lăng, từ lv20 (bổ sung ở T2-3a-fix; ở T2-3a còn thiếu) |

### Vì sao 4 phái còn lại chờ T2-3b (kiểm bằng quét instance, không đoán)

Quét `Region_S` của map nhà đã nạp, liệt kê mọi instance có script dưới `\npc\`: Thiếu Lâm world 103 chỉ có cửa hàng (3 NPC bán), NPC trợ giúp, 3 quái tháp lâm (`战斗_sll30_塔林盗贼01`) và 澄心, 玄觉, 知客僧; Ngũ Độc world 183 chỉ cửa hàng, NPC trợ giúp, quái và `路人_五毒弟子1`; Nga Mi world 13 có `emnpc02..06/09/11` + cửa hàng/quái; Thúy Yên world 154 có cửa hàng, quái, `路人_春香婆婆`, `路人_翠烟门弟子01/02`, `路人_郦秋水`. Đối chiếu với `server1` (`grep AddMagic|add_xx` toàn thư mục phái): trainer cấp 20 gốc của các phái này đều ở **map con chưa nạp** — Thiếu Lâm 方丈玄因 (`方丈禅室`, world 109), Ngũ Độc 桑珠 (`墨蛛寨`, world 186), Nga Mi 妙隐 `emnpc07` (`前殿`, world 16), Thúy Yên 尹含烟 (`主房`, world 161) — và trong map nhà chỉ có đúng một NPC dạy chiêu thuộc tập đích: Nga Mi `emnpc09` (add_em(40) gốc có 82 Req 20). `路人_玄觉` (Thiếu Lâm) chỉ dạy `add_sl(40)` = chiêu 16 (Req 30, ngoài phạm vi). Vì vậy Thiếu Lâm, Ngũ Độc, Thúy Yên chưa có trainer nào trong map nhà đã nạp, còn Nga Mi chỉ mở 82. Không chèn NPC giả vào `Region_S` map nhà; phần còn lại thuộc **T2-3b (nạp map con 109/186/16/161)**.

### Test

- `lua_vm::tests::home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction` (mới, 6 phái): tập kỳ vọng tính từ `Skills.txt` thật theo quy tắc dải id ở trên (không nhập tay danh sách) và kiểm từng dòng bảng trong script khớp `{id, Req, tên}` của `Skills.txt`; với mỗi cấp 1..22 người đúng phái nói chuyện (đúng chiêu `ReqLevel ≤ cấp` và không hơn, mỗi chiêu một thông báo “Học được kỹ năng …” không chữ Hán, cấp chiêu 0); nói chuyện lần hai không dạy thêm/không nhân đôi; chạy `go()` nhập môn thật của recruiter rồi trainer ở lv10 và lv20 ⇒ tập chiêu = hợp (nhập môn ∪ tập trainer) không trùng dòng, tập nhập môn không đổi; người của 10 phái khác (kể cả Đường Môn) và người chưa có phái ở lv60 không học được gì, không có thông báo.
- `listen::tests::faction_home_trainers_teach_by_level_over_protocol_with_real_map_npcs` (mới, giao thức `talk`/`addskill`): NPC dựng bằng `boot` → `load_map` → `build_npcs` trên world 60, 84, 49, 131, 115, 13 (không tự insert NPC); mỗi trainer tìm theo đường dẫn script đúng 1 instance `kind 3`; lv9 không học; lv10 học đúng tập Req≤10; `addskill` cộng điểm được; lv19 không học thêm; lv20 học nốt; nói lại không nhân đôi; kết quả lưu qua store (kể cả điểm chiêu đã cộng); người phái khác/không phái không học; đứng xa 1000 đơn vị ⇒ `fail too_far`; lời thoại không lộ chữ Hán.
- `listen::tests::baling_recruit_then_cai_bang_home_trainer_teaches_the_rest_over_protocol` (mới): chuỗi thật Ba Lăng → warp `115 48032 117504` → `talk` 何人我 (instance world 115): sau nhập môn có 119, 122; lv10 học thêm 115–118; lv20 học thêm 120, 121; DB lưu world 115 + phái 丐帮.
- Hồi quy: `baling_faction_recruiters_matrix_gate_join_skills_and_warp` (không đổi khẳng định tập chiêu nhập môn T2-1/T2-1fix), `baling_main_route_dialogs_have_no_han_over_protocol`, `real_overlay_and_keys_in_repository_scripts`, test Đường Môn, đều xanh.
- Fail-trước: tạm đổi dòng `{33, 20, …}` thành `{33, 10, …}` trong `twnpc02.lua` làm test lua_vm rớt (assert tập chiêu theo cấp); khôi phục (`cmp` khớp bản lưu) thì xanh.

### Bổ sung theo verifier T2-2h (cùng commit)

- `lua_vm.rs` test ma trận tuyển phái Ba Lăng: ca Võ Đang (world 81) và Thiên Vương (world 59) đổi `repo_loaded: false` → `true` theo finding của verifier T2-2h; `go()` chạy trên dữ liệu repo, `warped` đúng toạ độ nhân 32, ô đích đi được; test ma trận xanh với cả 9 ca `repo_loaded: true` (`grep -c "repo_loaded: true"` = 9, `repo_loaded: false` = 0 trong `lua_vm.rs`). Câu ở mục T2-2h đã được rà lại cho khớp.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (client 92, gameserver 133, giao thức 11, 7, 2, 1, 14, 10).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa engine, không sửa dữ liệu map/NPC instance. Lát **T2-3b**: nạp map con 109 (方丈禅室), 186 (墨蛛寨), 16 (前殿 Nga Mi), 161 (主房) và, nếu cần, 81/83/84 của Nga Mi không có trainer gốc ở server1; đồng thời quyết định chiêu Req≤20 không có trong bảng server1. Commit **local-only, chưa push**.

## T2-3a-fix — chiêu 49 (地焰机关) của Đường Môn

- Dữ liệu `data/server/settings/Skills.txt` (đọc GB18030, cột theo header): `SkillId=49`, `SkillName=地焰机关`, `ReqLevel=20`, `SkillStyle=4` (bẫy, cùng loại 46 刀刃机关), `EqtLimit=-2`, `HorseLimit=0`, `LvlSetScript=\script\skill\saolin\易筋经.lua`. Thuộc dải Đường Môn 43–59 theo đúng quy tắc T2-3a, `ReqLevel ≤ 20`, không nằm trong danh sách loại trừ (`取消`, 94, 22, ≥185, 53 Req 0) ⇒ thuộc tập đích; các id khác của dải có Req ≥ 30 (50, 51, 52, 54–59) hoặc là 53 nên không đổi tập.
- Sửa `data/server/script/两湖区/巴陵县/npc/巴陵县_唐门弟子对话.lua` (GB18030, CRLF), hàm `LearnTangmenSkills()` (dòng 87–): thêm dòng `{49, 20, "地焰机关"},` sau `{48, 20, "心眼"},` và đổi vòng lặp `for i = 1, 6` → `for i = 1, 7`. Vá bằng bytes: `decode(encode(x)) == x` đúng trước và sau; diff chỉ 2 dòng thêm/1 sửa; cơ chế `HaveMagic == -1` + `Msg2Player("学会唐门技能“..”。")` giữ nguyên; 43–48, điều kiện vào phái và mọi dòng khác không đổi. Chỉ sửa file này vì đệ tử Ba Lăng là NPC duy nhất dạy Đường Môn (`go()` và nhánh `GetFaction()=="唐门"` đều gọi hàm này).
- Việt hoá: `data/vi/overlay.tsv` thêm 1 mục `地焰机关 → Địa Diễm Cơ Quan` (460 mục) để thông báo học chiêu không lộ chữ Hán (cùng quy cách `刀刃机关 → Đao Nhận Cơ Quan`). Bản dịch này là đề xuất theo chữ Hán, không có bản server1 đối chiếu.
- Test (chỉ các khẳng định tập chiêu lv20 của Đường Môn, giữ nguyên các khẳng định khác): `lua_vm::tests::tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10` — nhập phái lv10 chưa có 47/48/49; lặp ở lv10/lv15 vẫn chưa có 49; lv20 nói lại thêm đúng 3 chiêu (3 thông báo, gồm `Địa Diễm Cơ Quan`), nói tiếp không có gì mới, mỗi chiêu 43–49 đúng 1 bản; nhập thẳng ở lv20 → đủ 7 chiêu. `listen::tests::tangmen_disciple_learns_all_skills_over_protocol_and_can_attack_with_them` — giao thức thật: lv10 không có 47/48/49, lv19 không có 49, lv20 (7 điểm chiêu) có đủ 43–49 mỗi chiêu một bản, nói lặp không đổi, `addskill` từng chiêu → cấp 1, `attack` không trả `skill_not_learned` cho 49.
- Fail-trước: khôi phục script về `HEAD` thì cả hai test fail (thiếu thông báo 49 / thiếu 49 ở lv20); vá lại (`cmp` khớp bản lưu) thì xanh.
- Phạm vi: không đụng engine, dữ liệu map, script khác, `HANDOFF.md`. Commit **local-only, chưa push**.

## T2-3b — nạp 4 map con chứa trainer tầng 20 (world 109, 186, 16, 161)

- Mục tiêu: các trainer tầng 20 gốc của Thiếu Lâm (方丈玄因), Ngũ Độc (桑珠), Nga Mi (妙隐 `emnpc07`) và Thúy Yên (尹含烟) nằm ở bốn map con chưa nạp (xem T2-3a “Vì sao 4 phái còn lại chờ T2-3b”). Lát này chỉ nạp dữ liệu bản đồ (server + client), tên Việt minimap và test; **không sửa script trainer/engine/overlay** (viết lại trainer là lát T2-3c). Bốn world không phải đích warp của NPC tuyển Ba Lăng nên test ma trận warp không đổi.

### Đường dẫn bốn world (tự xác minh từ MapList + pak, không đoán)

- `data/server/settings/MapList.ini` và `data/client/settings/MapList.ini` (GBK) ghi: `109=中原北区\少林派\方丈禅室`, `186=江南区\五毒教\墨蛛寨`, `16=西南北区\峨嵋派\前殿`, `161=西南南区\翠烟门\主房`. `server1/settings/maplist.ini` và `Client_VLTK/settings/maplist.ini` ghi đúng bốn dòng này (đối chiếu từng id) ⇒ **repo khớp bản gốc, MapList không sửa**.
- Cả bốn đường dẫn **có thật** trong cả hai pak: `\maps\<đường dẫn>.wor` (server `server1/pak/maps.pak`, client `Client_VLTK/data/maps.pak`) và `...\v_<yyy>\<xxx>_Region_{S,C}.dat`. Không có `<lá>24.jpg` (minimap) trong pak client cho cả bốn (đều map trong nhà; client chỉ cảnh báo `no minimap *24.jpg` rồi vẫn hiện nhãn tên, như Thiên Nhẫn world 49).
- Đối chiếu từng lá với toàn bộ `MapList.ini` (và `WorldSet.ini`): `方丈禅室` (109), `墨蛛寨` (186) và `主房` (161) mỗi lá chỉ xuất hiện đúng một lần ở MapList nên không trùng map nào; **`前殿` trùng lá**: `16=西南北区\峨嵋派\前殿` và `60=两湖区\天王帮\前殿` (world 60 đã nạp từ trước, T2-3a trainer 王佐). Vì vậy nhãn minimap của 前殿 phải phân biệt theo thư mục cha (xem mục Test bên dưới và mục T2-3c, nơi sửa lỗi này; ở commit T2-3b gốc khoá theo lá làm world 60 hiện sai “Nga Mi Điện”). Trước lát này bốn thư mục lá chưa có ở cả hai phía.
- `.wor` (rect lấy từ chính file của từng map; server và client giống nhau về rect):

| World | Lá | Rect (x0,y0,x1,y1) | Ô trong rect | `IsInDoor` | `.wor` server/client |
|---|---|---|---|---|---|
| 109 | 方丈禅室 | 99,98,100,99 | 2×2 = 4 | 1 | 328 / 328 B, giống hệt |
| 186 | 墨蛛寨 | 98,99,101,100 | 4×2 = 8 | 1 | 329 / 329 B, giống hệt |
| 16 | 前殿 | 98,98,101,99 | 4×2 = 8 | 1 | 326 / 328 B (khác `HaveMap` 1↔0 và một dòng trống ở bản client, cùng rect) |
| 161 | 主房 | 98,99,100,100 | 3×2 = 6 | 1 | 313 / 313 B, giống hệt |

### Kê khai nguồn (chỉ đọc; công cụ ngoài repo, tái lập được)

Tái lập: crate cargo phụ `ext2` (phụ thuộc `crates/jx-pak` theo đường dẫn; lệnh `get <root> <root>/package.ini <vpath> <out>` và `scan <root> <root>/package.ini <base> Region_S|Region_C x0 y0 x1 y1 [out]`, tên đường dẫn mã hoá GBK + `file_name_to_id`; tool `pak-export` build từ source cho sprite). Sprite: `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/<đường dẫn>> ground`, rồi chỉ chép file **chưa có** trong repo (`cp -n`, không ghi đè). Mọi trích xuất làm vào thư mục tạm trước (quy mô cả bốn map chỉ 2–8 Region mỗi map, nhỏ hơn mọi map đã nạp, nên không có map nào phải dừng ở bước kê khai).

| World | Region_S (pak có/trong rect) | Dung lượng S | Region_C (pak có/trong rect) | Dung lượng C | Ô ngoài rect (S / C) |
|---|---|---|---|---|---|
| 109 | 2/4 | 4.379 B | 3/4 | 37.888 B | 0 / 0 |
| 186 | 8/8 | 16.963 B | 8/8 | 135.222 B | 1 (2.100 B) / 2 (30.718 B) |
| 16 | 8/8 | 16.969 B | 8/8 | 108.600 B | 0 / 2 (10.555 B) |
| 161 | 6/6 | 12.781 B | 6/6 | 71.508 B | 0 / 1 (2.100 B) |

Quét viền rộng (0,0..150,150) cả hai phía; ô ngoài rect **không trích** (ngoài rect `.wor`).

| Nhóm | File | Dung lượng |
|---|---|---|
| Server `.wor` (4) + Region_S (24) | 28 | 52.388 B |
| Client `.wor` (4) + Region_C (25) | 29 | 354.516 B |
| Client sprite ground (`pak-export ground`: 86 tên từ Region_C, 86 có trong pak, 0 thiếu) | 40 **mới** (7 đã có và giống hệt; 39 đã có nhưng khác → giữ bản repo, không ghi đè) | 1.115.270 B |
| **Tổng** | **97 file** (+ `WorldSet.ini` sửa, 0 `MapList.ini`) | **1.522.174 B ≈ 1,5 MB** |

- Sprite mới đều là nội thất (`美术图素/城市/通用/室内/...` tường, thảm, bàn ghế, bình phong), `寺庙道观/室内` (bồ đoàn, bàn thờ, tượng Phật) và 1 tranh `门派/翠烟门/室内`. Cả bốn map có đúng 1 NPC instance (xem dưới).
- Trích 4 NPC instance thật trong Region_S (đường dẫn script là chuỗi GBK nguyên văn trong `Region_S.dat`, đã đối chiếu lại ở T2-3c): world 109 `方丈玄因` → `\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua`, 186 `桑珠` → `\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua`, 16 `妙隐` → `\script\西南北区\峨嵋派\前殿\npc\emnpc07\emnpc07.lua`, 161 `尹含烟` → `\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua`.

### WorldSet / boot

- `data/server/maps/WorldSet.ini`: thêm `World54=109`, `World55=186`, `World56=16`, `World57=161` (slot tiếp theo ngay sau `World53=115`, CRLF + dòng trống cuối giữ nguyên), `Count=58` (diff đúng 4 dòng thêm, 1 dòng `Count` đổi). Slot hiện tại tự kiểm: cuối file đúng `World53=115` + dòng trống trước khi thêm.
- Boot thật (`JX_DB_PATH` file tạm, cổng 0, đọc từ log): `worlds 58 listed, 54 loaded`; `ok  world 109  slot 54  4 regions  indoor=true`, `world 186  slot 55  8 regions`, `world 16  slot 56  8 regions`, `world 161  slot 57  6 regions` (đều `indoor=true`); map nạp `world 109  2 cells  1 npcs`, `world 186  8 cells  1 npcs`, `world 16  8 cells  1 npcs`, `world 161  6 cells  1 npcs`; `loaded 52 maps, 17109 cells, 17419 npcs` (17085 + 2 + 8 + 8 + 6 = 17109; 17415 + 4 = 17419 khớp); `lua files 873` (không đổi). 54 = 58 trừ 4 world thiếu `.wor` (63, 64, 88, 89); 52 map nạp thật (trước 48). Số đọc từ log boot thật, không cộng nhẩm.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 58 slot, 54 loaded, thêm khẳng định cả 4 world 109/186/16/161 ở trạng thái `Loaded`.
- Test ma trận warp Ba Lăng và test giao thức TCP giữ nguyên (bốn world không phải đích warp).
- Fail-trước: tạm dùng `WorldSet.ini` bản HEAD (54 slot, không có bốn world; dữ liệu map giữ nguyên) thì `boots_the_gameserver_tree` rớt `left: 54, right: 58`; khôi phục (`cmp` với bản lưu khớp) thì xanh.
- `bins/client/src/minimap.rs`: `display_map_name` thêm bốn lá thư mục thật: `方丈禅室` → `Thiền Phòng`, `墨蛛寨` → `Mặc Chu Trại`, `前殿` → `Nga Mi Điện`, `主房` → `Thúy Yên Phòng`; test `display_map_name_covers_loaded_tier1_maps` thêm 4 ca (109, 186, 16, 161) khẳng định không còn chữ Hán. Lệch nhỏ so với gợi ý ban đầu: world 186 dùng `Mặc Chu Trại` (Hán-Việt của 墨蛛寨) thay vì `Ngũ Độc`, để nhãn không trùng nhãn world 183 `Ngũ Độc` (hai map khác nhau). **Lỗi phát hiện sau (verifier T2-3b, sửa ở T2-3c):** khoá `前殿` theo lá làm world 60 (`两湖区\天王帮\前殿`) cũng hiện “Nga Mi Điện”; đã đổi sang phân biệt theo thư mục cha (xem mục T2-3c).

### Ảnh client thật

- Qua giao thức thật (server `JX_DEV=1 JX_DB_PATH=<file tạm>` cổng 0, script Python ngoài repo): tạo 4 tài khoản/nhân vật (`Hero109`, `Hero186`, `Hero16`, `Hero161`, lv10) rồi đặt trong DB tạm `characters.world/x/y` ngay dưới NPC trainer của từng map (toạ độ NPC lấy từ lệnh `npcs` của server đã boot: 方丈玄因 `(51271,101738)`, 桑珠 `(51111,102122)`, 妙隐 `(51438,101419)`, 尹含烟 `(50807,102412)`); client thật `JX_AUTOLOGIN` + `JX_SHOT`.
- **Cả 4 world đã chụp** (local, `out/` gitignore, 800×600): `out/shots/m2-submap-109.png` (= `out/shots/m2-submap.png`), `m2-submap-186.png`, `m2-submap-16.png`, `m2-submap-161.png`. Quan sát: 109 phòng phương trượng gạch xám, tủ sách, đỉnh hương, trainer `方丈玄因`; 186 sảnh thảm đỏ, bình phong, trainer `桑珠`; 16 điện có tượng Phật, trainer `妙隐`; 161 phòng thảm xanh, bàn tròn, trainer `尹含烟`. Terrain/nội thất không vỡ hình; nhãn minimap lần lượt **`Thiền Phòng`**, **`Mặc Chu Trại`**, **`Nga Mi Điện`**, **`Thúy Yên Phòng`**; log client 0 dòng `missing sprite`, pathfind nạp 3/8/8/6 lưới vật cản; chỉ có `WARN no minimap *24.jpg` (pak không có jpg minimap cho map trong nhà) và `WARN audio: no music configured` (ngoài phạm vi).
- Cách chụp: màn hình máy đang khoá nên `JX_SHOT` mặc định ra ảnh đen; dùng hook offscreen tạm trong `bins/client/src/main.rs` (camera `RenderTarget::Image` + `IsDefaultUiCamera`, env `JX_OFFSCREEN=800x600`, chụp sau 6 s theo đồng hồ thực). Do map con chỉ có 2–8 Region nên điều kiện chụp `view.loaded.len() >= 9` không bao giờ thoả; hook tạm hạ còn `>= 1` và bỏ điều kiện `stats.skills` không rỗng (nhân vật mới chưa có chiêu). Hook được **khôi phục bằng `git checkout bins/client/src/main.rs`, không nằm trong commit**.

### Sửa HANDOFF

- `HANDOFF.md`: cấu trúc `data/server` 54 listed/50 có `.wor`/48 map nạp → **58/54/52** (theo boot thật) kèm 4 map con; số `overlay.tsv` `459` → `460` ở dòng còn ghi số cũ (verifier T2-3a chỉ ra lệch này; `wc -l data/vi/overlay.tsv` = 461 dòng gồm 1 dòng tiêu đề); thêm 4 tên Việt vào ghi chú minimap; câu “chờ T2-3b” đổi thành map con đã nạp, script trainer ở lát T2-3c; danh mục mục BAO_CAO thêm T2-3a, T2-3b.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (client 92, gameserver 133, giao thức 11, 7, 2, 1, 14, 10).

### Phạm vi / lát sau

- Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa script trainer/overlay/engine. Không nạp script NPC/trap bên trong 4 map: kiểm `git ls-files data/server/script` cho thấy script của 4 trainer (`方丈玄因`, `路人_桑珠`, `emnpc07`, `路人_尹含烟`) **chưa có trong repo** (chỉ có `trap/前殿to峨嵋派.lua`), nên bốn NPC đã có instance nhưng chưa có hội thoại; T2-3c phải viết lại script theo mẫu T2-3a (không có bản server1 trong repo để chép nguyên). Ô ngoài rect (186: 1 S + 2 C; 16: 2 C; 161: 1 C) không trích. Commit **local-only, chưa push**.

## T2-3c — 4 trainer tầng 20 ở map con (world 109, 186, 16, 161) dạy nốt chiêu Req≤20 còn thiếu; sửa nhãn minimap 前殿

### Script đã viết (đường dẫn = chuỗi nguyên văn trong `Region_S.dat` của từng map, quét GBK; mỗi trainer đúng 1 instance `kind 3`)

| Phái | World (map) | Script mới (UTF-8+BOM, CRLF) | Trainer | Chiêu dạy (id/ReqLevel) |
|---|---|---|---|---|
| 少林派 Thiếu Lâm | 109 (方丈禅室) | `\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua` | 方丈玄因 (Phương Trượng Huyền Nhân) | 3, 4, 5, 6, 7, 8, 9 (/10), 11, 12, 13 (/20) |
| 五毒教 Ngũ Độc | 186 (墨蛛寨) | `\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua` | 桑珠 (Tang Châu) | 60, 61, 62, 64 (/10), 66, 67 (/20) |
| 峨嵋派 Nga Mi | 16 (前殿) | `\script\西南北区\峨嵋派\前殿\npc\emnpc07\emnpc07.lua` | 妙隐 (Diệu Ẩn) | 77, 79, 81 (/10), 83, 84 (/20) |
| 翠烟门 Thúy Yên | 161 (主房) | `\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua` | 尹含烟 (Doãn Hàm Yên) | 95, 96, 97, 100, 101 (/10), 103, 104 (/20) |

Tên và ReqLevel từng dòng lấy từ `Skills.txt` của repo (test kiểm từng dòng). Đối chiếu tên với `server1/settings/skills.txt` (TCVN3): các chiêu 5, 7 (Thiếu Lâm), 61 (Ngũ Độc), 96 (Thúy Yên) có dấu `(##)` ở server1 nhưng vẫn thuộc tập đích theo quy tắc T2-3a. Thư mục `\script\西南北区\峨嵋派\前殿\npc` chưa có trước đó (chỉ có `trap/前殿to峨嵋派.lua`), các thư mục khác cũng mới; không đụng file đã có.

Cấu trúc đúng mẫu T2-3a (`twnpc02`/`trnpc02`/`emnpc09`), không comment: `main()` → nếu `GetFaction()` đúng tên Hán của phái (`少林派`/`五毒教`/`峨嵋派`/`翠烟门`) thì `LearnSkills()` rồi `Say(lời trainer, 0)`, ngược lại chỉ `Say(lời xã giao, 0)`. `LearnSkills()`: bảng `{id, ReqLevel, tên}`, nếu `GetLevel() >= ReqLevel` và `HaveMagic(id) == -1` thì `AddMagic(id)` (cấp 0, dùng điểm chiêu qua `addskill`) và `Msg2Player("学会<phái>技能："..tên)`. Không `Include`, không dùng hàm ngoài những hàm engine đã cài. Không sửa engine, dữ liệu map, script trainer/tuyển cũ.

### Bảng chiêu Req≤20 sau T2-3c (cập nhật các dòng “chờ T2-3b” của T2-3a)

| Phái | Chiêu Req≤20 (id/Req) | Đường học |
|---|---|---|
| Thiếu Lâm | 10/10 | NM Ba Lăng (cùng 14/30) |
| | 3, 4, 5, 6, 7, 8, 9 (/10), 11, 12, 13 (/20) | **方丈玄因 world 109**, theo cấp |
| Ngũ Độc | 63/10, 65/20 | NM |
| | 60, 61, 62, 64 (/10), 66, 67 (/20) | **桑珠 world 186**, theo cấp |
| Nga Mi | 80/10 | NM |
| | 82/20 | 穆云慈 `emnpc09` world 13 (T2-3a) |
| | 77, 79, 81 (/10), 83, 84 (/20) | **妙隐 world 16**, theo cấp |
| Thúy Yên | 99/10, 102/20 | NM |
| | 95, 96, 97, 100, 101 (/10), 103, 104 (/20) | **尹含烟 world 161**, theo cấp |

Từ lát này cả 10 phái đều có đường học cho mọi chiêu Req≤20 trong dải của phái (test lua kiểm tính đầy đủ, xem dưới); chiêu 53 (Đường Môn, Req 0) vẫn cố ý không dạy.

### Việt hoá

`data/vi/overlay.tsv` thêm **39** mục (460 → **499** mục): 3 tiền tố mới `学会少林技能：`, `学会五毒技能：`, `学会翠烟技能：` (Nga Mi dùng lại `学会峨嵋技能：` của T2-3a, không thêm), 8 câu trainer (mỗi trainer: câu chào cho đúng phái, câu cho người khác), 28 tên chiêu. Tên chiêu dịch Hán-Việt theo chữ Hán của repo, đối chiếu tên TCVN3 của `server1`; khác chữ Hán nên lấy chữ Hán của repo: 13 `清心梵音` → `Thanh Tâm Phạn Âm` (server1 là “Lập Địa Thành Phật”), 67 `雷动九天` → `Lôi Động Cửu Thiên` (server1 “Cửu Thiên Cuồng Lôi”), 97 `碧烟刀法` → `Bích Yên Đao Pháp` (server1 “Thúy Yên Song đao”). Tên NPC: `玄因` theo glossary sẵn có (“Huyền Nhân đại sư”), các tên còn lại dịch theo âm Hán-Việt (Tang Châu, Diệu Ẩn, Doãn Hàm Yên) — đề xuất, không có bản đối chiếu. Mọi khoá là chuỗi nguyên văn trong script; đã kiểm các khoá ngắn (`望月`, `冰魂`, `治疗术`, `秋风叶`, `金刚护体`) không xuất hiện ở script khác (tìm cả UTF-8 và GB18030 trong `data/server/script`).

### Test

- `lua_vm::tests::home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction`: thêm 4 ca (`HOME_TRAINER_CASES` 6 → 10) với `only` là tập còn thiếu của từng phái; kiểm từng dòng bảng khớp `Skills.txt`, mọi cấp 1..22 (đúng chiêu `Req ≤ cấp`, mỗi chiêu một thông báo “Học được kỹ năng …” không chữ Hán, cấp chiêu 0), nói lại không nhân đôi, nhập môn thật + trainer ở lv10/lv20 ra hợp tập không trùng, người của 10 phái khác và người chưa có phái ở lv60 không học gì, không thông báo. Series của ca nay lấy từ ca Ba Lăng cùng phái thay vì `match` tay (cùng giá trị cho 6 ca cũ).
- `lua_vm::tests::recruiter_plus_trainers_cover_the_whole_req_20_faction_range_at_lv20` (mới, 9 phái có trainer map nhà): `go()` nhập môn thật ở lv20 rồi mọi trainer của phái; tập học được ⊇ mọi id trong dải phái có `ReqLevel ≤ 20` (trừ `取消` và 94), và phần dư chỉ là chiêu nhập môn Req>20 (14/122/179).
- `listen::tests::tier20_submap_trainers_teach_the_remaining_skills_by_level_over_protocol_with_real_map_npcs` (mới, giao thức `talk`/`addskill`, 4 phái): NPC dựng bằng `boot` → `load_map` → `build_npcs` trên world 109/186/16/161 (không tự insert); mỗi trainer tìm theo đường dẫn script đúng 1 instance `kind 3`; lv9 không học; lv10 đúng tập Req≤10; `addskill` cộng điểm; lv19 không thêm; lv20 học nốt; nói lại không nhân đôi; lưu qua store (kể cả điểm chiêu đã cộng); người phái khác/không phái không học; đứng xa 1000 ⇒ `fail too_far`; mọi dòng thoại/thông báo không chữ Hán.
- `listen::tests::baling_recruit_then_shaolin_abbot_in_world_109_teaches_the_rest_and_survives_relog` (mới, giao thức): nhân vật lv20 nhập Thiếu Lâm qua NPC thật ở Ba Lăng (warp 103, có 10 và 14), đặt ở world 109 tại toạ độ NPC 方丈玄因 lấy từ dữ liệu map đã nạp, `talk` một lượt nhận đủ 3–9, 11–13 (10 thông báo, tập = 3–14), nói lại không thêm; DB có world 109, phái 少林派 và đủ chiêu; `logout` + đăng nhập lại: chiêu còn nguyên, vị trí world 109, nói lại không nhân đôi.
- Fail-trước: tạm đổi dòng `{13, 20, …}` thành `{13, 10, …}` trong script Thiếu Lâm và `{83, 20, …}` thành `{83, 10, …}` trong `emnpc07.lua` thì hai test (lua_vm trainer theo cấp và listen 4 phái) rớt; khôi phục (`cmp` với bản lưu khớp) thì xanh. Test minimap: tạm đổi nhánh `天王帮` thành “Nga Mi Điện” thì `display_map_name_covers_loaded_tier1_maps` rớt ở world 60; khôi phục thì xanh.
- Hồi quy: trainer T2-3a, nhập môn Ba Lăng, Đường Môn, `real_overlay_and_keys_in_repository_scripts` đều xanh.

### Sửa theo verifier T2-3b (cùng commit)

- **Nhãn minimap `前殿` (BLOCK)**: `bins/client/src/minimap.rs` `display_map_name` khoá `前殿` theo lá làm world 60 (`两湖区\天王帮\前殿`, `World08=60`, đã nạp) hiện sai “Nga Mi Điện”. Nay `前殿` được phân biệt theo thư mục cha: dưới `峨嵋派` → `Nga Mi Điện` (world 16), dưới `天王帮` → `Thiên Vương Điện` (world 60), thư mục cha khác giữ tên gốc. Lựa chọn tên: danh sách `display_map_name` chưa có map Thiên Vương nào (cả `天王帮` lá của world 59 chưa có nhãn, ngoài phạm vi) nên theo đúng mẫu đặt tên của “Nga Mi Điện” (tên phái + `Điện` cho 前殿) ⇒ `Thiên Vương Điện`. Test `display_map_name_covers_loaded_tier1_maps` thêm ca world 60 và khẳng định nhãn world 16 khác world 60.
- Rà lá khác của T2-3b bằng toàn bộ `MapList.ini` + `WorldSet.ini`: `方丈禅室`, `墨蛛寨`, `主房` mỗi lá chỉ một map; và trong mọi map đã nạp, `前殿` là lá trùng duy nhất. Các khoá `五毒`, `翠烟`, `少林派`, `峨嵋派`, `昆仑派`, `丐帮`, `天忍教室内3`, `唐门`, `巴陵县` cũng chỉ ứng với đúng một map.
- **Tài liệu (BLOCK)**: sửa câu “Các lá … chưa trùng lá của map đã nạp khác” ở mục T2-3b (nêu 前殿 trùng world 60).
- **Tài liệu (CHECK)**: sửa đường dẫn script world 109 thành `\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua` (không phải `方丈玄因.lua`) và ghi đủ đường dẫn thật của cả 4 instance (quét lại `Region_S.dat`).

### Tài liệu

`HANDOFF.md`: câu chiêu Req≤20 của 4 phái đổi từ “chờ T2-3c” sang đường học thật; vì lát này đổi số nên cập nhật cùng: script Lua 873 → 877 (hai chỗ) và `overlay.tsv` 460 → 499 mục, thêm nhãn world 60; danh mục mục BAO_CAO thêm T2-3c. `BAO_CAO.md` dòng thống kê `.lua` 873 → 877.

### Gate

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit); vì `verify.sh` lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp: mọi nhóm `ok`, 0 failed (client 92, gameserver 136, giao thức 11, 7, 2, 1, 14, 10).

### Phạm vi

Không đụng DB thật, không chạy binary server clone, không mở `accounts.txt`, không sửa engine, không sửa script trainer/tuyển cũ, không nạp map mới. Chiêu server1 dạy qua quest muộn hơn (xem T2-3a) vẫn là lệch có chủ ý đã chấp nhận. Commit **local-only, chưa push**.

## M2.6d — dùng vật phẩm về thành 土地符 (`use <uid>`) ghi điểm quay về; xa phu “Nơi trở về” đưa về đúng điểm đó một lần

### Ngữ nghĩa chốt từ C++ (`original-jxonline-minhphung/shared/Core/Src`, chỉ đọc)

- `KItemList::EatMecidine` (`KItemList.cpp:1055-1085`), nhánh `item_townportal` (genre 5 trong `KItem.h`): nếu `Npc.m_FightMode == FALSE` thì **trả FALSE** — client báo “无法在这里使用土地符！”, **vật phẩm không bị trừ**; ngược lại (server) gọi `Player.UseTownPortal()` rồi **luôn** `Remove(nIdx)` — tiêu hao đúng 1 vật phẩm ở tầng item, và nếu đang ngồi (`do_sit`) thì đứng dậy.
- `KPlayer::UseTownPortal` (`KPlayer.cpp:4460-4480`): ghi `m_sPortalPos = {subworld hiện tại, GetMpsPos(), m_nTime = TOWN_PORTAL_TIME(1800)}` (**ghi đè** điểm cũ, không kiểm gì thêm), rồi **`ChangeWorld(m_sDeathRevivalPos)` và `SetFightMode(0)`** — tức dùng 土地符 chính nó đưa người chơi về điểm hồi sinh (thành). `m_nTime` chỉ được so `<= 0` ở `BackToTownPortal`, không nơi nào giảm nó nên điểm không hết hạn.
- `BackToTownPortal` (đã cài ở M2.2-fix qua `ReturnFromPortal`): dịch chuyển tới điểm đã ghi, xoá điểm, bật fight; menu `TownPortalFun` gọi nó.
- Điều kiện duy nhất: **đang ở chế độ chiến đấu** (`fight_state != 0`); ở khu an toàn thì từ chối, không trừ vật phẩm. Không có điều kiện cấp/phái.

### Dữ liệu `TownPortal.txt`

- Đã nằm sẵn trong repo, **không port gì thêm**: `data/server/settings/item/TownPortal.txt` (bản `data/client/settings/item/` giống hệt, đã `cmp`). Một dòng: `土地符`, `道具种类 5`, `\spr\item\special\Obj_TownPortal.spr`, `对应物件索引 38`, giá 500. `boot.rs` đã liệt kê file này sẵn.
- `ItemCatalog.town_portals` (`item.rs`) nạp các dòng có `道具种类 == 5` bằng `DataRoot` như các bảng khác; file thiếu → tập rỗng, không lỗi boot. Vật phẩm mang `detail = TOWN_PORTAL_DETAIL (100)` (ngoài dải trang bị 0..=9) và `particular = chỉ số dòng`; `is_town_portal` kiểm cả tên khớp dòng nên item bị làm giả không qua. Dạng này vẫn lưu/đọc qua JSON bag hiện có, không đổi schema, không đổi định dạng dây `bag/eq`.

### Server (`listen.rs`, lệnh `use <uid>`)

Trước đây **không có** lệnh dùng vật phẩm (chỉ `equip/unequip/dropitem/sell`), nên thêm lệnh tối thiểu. Thứ tự: không có uid trong túi → `fail no_item`; không phải vật phẩm về thành → `fail not_usable` (không đổi gì; vật phẩm khác chưa có cơ chế dùng); `fight_state == 0` → `msg …` + `fail town_portal_peace` (không trừ); không tìm được điểm hồi sinh → `fail no_revive_point`. Hợp lệ: ghi `return_pos = (world, x, y)` hiện tại (ghi đè nếu đã có), xoá 1 vật phẩm khỏi túi, chuyển tới điểm hồi sinh `rev_pos` (dùng lại `resolve_revive_target` của đường chết, nếu không phân giải được thì rơi về điểm xuất phát server), `fight_state = 0`, đứng dậy nếu đang ngồi, huỷ shop/hội thoại, `commit_change` (lưu lỗi → hoàn nguyên toàn bộ, trả `fail save_failed`). Trả `msg`, `stat`, `inv`, `warp w x y`, `ok use <uid>`.

### Client

`inv_ui.rs`: client **chưa có** đường dùng vật phẩm — mọi click trái lên ô túi đều gửi `equip`. Thêm `is_equippable_detail` (detail ≤ 9) và `pending_use`: click ô túi có detail > 9 gửi `use <uid>` (`main.rs`), vật phẩm trang bị giữ nguyên `equip`. Hiện UI chỉ có click đơn (không có nhấp đúp), nên dùng cùng thao tác click đã dùng để mặc đồ.

### Test (giao thức thật qua `command`, store trong bộ nhớ; vật phẩm đặt thẳng vào túi qua `Role` vì chưa có shop/rơi 土地符 — như các test túi khác)

- `use_town_portal_records_the_field_point_then_the_driver_menu_returns_once_over_protocol`: nhân vật ở world 11 (3224,5433)·32, đang ngồi, cầm 土地符 + 1 trang bị; lưu lỗi → hoàn nguyên đủ (túi, điểm, vị trí, trạng thái ngồi); lưu ổn → `warp 53 50432 100864`, DB có `return_*` đúng toạ độ, túi còn 1 món, fight 0, đứng dậy; xa phu 9201 chọn “Nơi trở về” → `warp 11 …` đúng điểm, điểm xoá (DB `return_world = 0`), tiền không đổi; chọn lần hai không warp, vị trí và tiền giữ nguyên. Đây là vòng kín dùng → xa phu → về.
- `use_town_portal_overwrites_an_older_point`: điểm cũ bị ghi đè.
- `use_rejects_unusable_missing_and_peaceful_cases_without_changing_anything`: trang bị (`not_usable`), uid sai, thiếu/sai đối số, chưa đăng nhập, người khác không sở hữu, khu an toàn (`town_portal_peace`) — mọi trường hợp trạng thái và bản lưu DB không đổi.
- `town_portal_catalog_loads_the_real_row_and_is_empty_without_the_file`: nạp đúng 1 dòng thật; thư mục dữ liệu rỗng → tập rỗng; item làm giả bị loại.
- Client: `is_equippable_detail_splits_gear_from_usable_items`.
- Hồi quy: toàn bộ test nhặt/mặc/lưu túi/xa phu/ReturnFromPortal hiện có xanh (chạy trọn workspace).

### Phạm vi / chưa làm

Chưa có nguồn nhận 土地符 trong game (shop/rơi/nhiệm vụ) — thuộc lát khác; chưa có vật phẩm dùng được nào khác (thuốc…). Không sửa data map/script tuyển phái/overlay, không nạp map. Commit **local-only, chưa push**.

## M2.6d-fix — client giữ đúng `detail=100` của 土地符 khi parse `bag` (không clamp về 9)

- **Lỗi (BLOCK verifier)**: `bins/client/src/inv_ui.rs:211` trong `ClientItem::parse_fields` clamp `detail` về `0..=9`, nên dòng `bag … 100 …` của server (土地符, `TOWN_PORTAL_DETAIL = 100`) bị client đọc thành `detail = 9`. Hệ quả `is_equippable_detail(item.detail)` luôn true, click ô 土地符 gửi `equip <uid>` thay vì `use <uid>`, server trả `fail invalid_slot` — đường dùng 土地符 phía client chết; test cũ chỉ test hàm thuần nên không bắt được.
- **Sửa**: đổi clamp `detail` thành `clamp(0, 255)` (đủ dải `u8`, giữ nguyên cách parse các trường khác). Thêm test `parse_fields_preserves_town_portal_detail_above_equip_range`: dòng `bag` đúng định dạng server cho 土地符 (`500 100 0 0 1 1 -1 0 0 0 0 0 500 none \spr\item\special\Obj_TownPortal.spr 土地符`) parse ra `detail == 100` và `!is_equippable_detail(detail)`; dòng trang bị `detail = 9` vẫn parse ra `detail == 9` và `is_equippable_detail(detail)`.
- **Rà soát giả định `detail ≤ 9` phía client**: chỉ còn `equip_slot_for_detail` (nhánh `_ => 0`), `ACTIVATED_BY[slot_idx]` (slot luôn 0..=9), `EQUIP_SLOT_LABELS` và `npcres::weapon_res` (nhánh `_ => default`) — mọi chỗ đều có fallback an toàn, không có clamp/index/slice theo `detail` gây panic hay hiển thị sai với `detail = 100`.
- **Gate**: xem kết quả ở báo cáo worker; commit **local-only, chưa push**.

## M-obj — tương tác vật thể trên bản đồ: lệnh `obj <id>` chạy script obj (ngọc bội 紫烟玉佩 Ba Lăng kích hoạt được; portal Đường Môn chưa có instance trong dữ liệu)

### Điều tra dữ liệu (đọc nhị phân ngoài repo bằng python, chỉ đọc)
- `Region_S.dat` có 6 section; server đọc section 1 (trap, `region.rs::collect_traps_in_region`) và 2 (NPC, `npcs_in_region`). **Section 3 là obj**: `KObjFileHead` (`u32 count` + 8 byte dành riêng), rồi `count` record `KSPObj` 24 byte cố định `{i32 template (0), i16 state (4), u16 bioIndex (6), i32 x, y, z (8/12/16), char dir (20), bool skipPaint (21), u16 script_len (22)}` + `script_len` byte đường dẫn script GBK (chuỗi như NPC, không phải id số như trap). Kiểm: `12 + Σ(24 + script_len)` = đúng độ dài section ở cả 20 file có obj, không dư byte.
- `ObjData.txt` (`settings/obj`, 334 dòng) **không có cột script** (`ScriptName` rỗng ở mọi dòng): script nằm ở instance trong Region_S, template chỉ cho `Name`, `Kind` (`Prop`/`Box`/…), `LifeTime`, ảnh. `template` của instance = cột `DataID`.
- Section 3 của Region_C (client) có obj khác (template 313–323, trang trí, script rỗng) — không trùng với obj tương tác của server; client không parse section này. Vì vậy server là nguồn duy nhất của obj tương tác và gửi cho client qua giao thức (xem dưới).
- Ba Lăng (world 53): 10 obj, gồm `\script\两湖区\巴陵县\obj\玉佩.lua` (template 303 紫烟玉佩, `Prop`, LifeTime 2400, x=57712 y=96746) và 9 bia/cột/rương (`Box`/`Prop`), script đều có trong repo.
- Đường Môn (world 25): 10 obj (告示牌/储物箱/tmobj01), script **không** có trong repo (chỉ có `传送门1/2`). **Không có obj instance nào trỏ tới `传送门` trong bất kỳ `Region_S.dat` của repo** (quét GBK toàn `data/server/maps`: 0 hit; cũng 0 hit trong `data/client` ngoài file .lua). Server1 chỉ có 845/2310 ô Đường Môn trong pak (M2.2). Kết luận dữ liệu: hai script 传送门 hiện không gắn vào vật thể nào trong dữ liệu đang có → **portal Đường Môn chưa thể kích hoạt bằng instance thật**; điểm nghẽn là dữ liệu vị trí obj 传送门 (không có ở Region_S đã nạp), không phải cơ chế.

### Ngữ nghĩa chốt từ C++ (`original-jxonline-minhphung`, chỉ đọc)
- `KProtocolProcess::ObjMouseClick` (server): chỉ `Obj_Kind_Box` (state CLOSE) và `Obj_Kind_Prop` (state DISPLAY) chạy `KObj::ExecScript` (gọi `main` của script obj); khoảng cách tới obj ≤ `defMAX_EXEC_OBJ_SCRIPT_DISTANCE = 200` (`GameDataDef.h`). Các Kind khác (Door, …) không chạy script.
- `SetPropState([state])` (`LuaSetObjPropState`, mặc định 1) với `Prop`: ẩn obj, `m_nBornTime = LifeTime`, giảm mỗi frame, về 0 thì hiện lại. Trước đây `SetPropState` là no-op ở repo.

### Server (`objects.rs` mới, `region.rs`, `listen.rs`, `lua_vm.rs`)
- `region.rs::objs_in_region` đọc section 3 → `LoadedMap.objs`. `objects.rs`: `ObjTemplateTable` (Name/Kind/LifeTime từ `ObjData.txt`), `build_objs` gán id 1.. theo thứ tự nạp các map (cùng kiểu id toàn cục theo thứ tự nạp như NPC nhưng **namespace riêng**, không trùng id NPC; `World.objs` cố định sau boot, chỉ `hidden_until` đổi).
- Lệnh giao thức mới `obj <obj_id>` (`listen.rs`): `fail login first` / `fail enter first` / `fail obj <obj_id>` (id không phải số) / `fail no_obj` (id không tồn tại, **ở world khác với nhân vật**, hoặc đang bị ẩn) / `fail not_interactive` (Kind không phải Box/Prop hoặc script rỗng) / `fail too_far` (`scene_dist > 200`, tức `defMAX_EXEC_OBJ_SCRIPT_DISTANCE`) / `fail lua …` (script lỗi hoặc không có trong repo). Hợp lệ → chạy `run_role_script(..., "main", None)` y như `talk` (commit/rollback `commit_change`, `state_sig`, `warped`, `bag_changed`, dialog qua `emit_script_outcome`), trả `ok obj`. Server không tin client: id và khoảng cách đều kiểm trên dữ liệu server; tọa độ do client gửi không được dùng.
- `SetPropState`: `ScriptOutcome.prop_hidden` (callback `cb_set_prop_state`); sau khi script thành công và commit xong, server ẩn obj **chỉ khi Kind là `Prop`** trong `LifeTime` frame (18 frame/giây, như tick game); Box giữ nguyên hành vi (không ẩn). Khi gọi từ script NPC thì bỏ qua. `obj_lock` (mutex ngoài cùng, giữ suốt lệnh `obj`) chặn hai người nhặt cùng một prop trong cùng một lúc.
- `npcs <x> <y> <rx> [ry]` thêm dòng `obj <id> <x> <y> <template> <box|prop> <tên_gạch_dưới>` cho obj tương tác, đang hiện, cùng world, trong vùng — chèn ngay trước `drops_end`, **không đổi dòng `npc`/`drop` cũ** và không thêm lệnh poll mới (chọn cách ít đổi giao thức nhất).
- Không đổi hành vi `talk`/`attack`/`choose`.

### Client (`mapobj.rs` mới, `main.rs`)
- Mạng: forward dòng `obj ` (như `drop `), gom vào `GroundLoot.obj_incoming`, đổi sang `obj_fresh` ở `drops_end`; `sync_map_objs` vẽ sprite `ObjData.ImageName` (frame 0) + nhãn tên, huỷ khi server không còn gửi (obj bị ẩn) hoặc khi warp.
- Click: `mapobj::pick` (hộp ±32 ngang, −48…+16 dọc quanh chân obj, chọn gần con trỏ nhất) khi con trỏ không đè UI/NPC/vật rơi → `p.obj_target`; đi tới (đường thẳng hoặc pathfind như nhặt đồ) đến ≤ 120 (`TRIGGER_DISTANCE`, < 200 của server) rồi gửi `obj <id>`. Bấm ô không có obj/NPC giữ nguyên hành vi di chuyển; click NPC/đánh quái/nhặt đồ không đổi (thứ tự ưu tiên NPC → vật rơi → obj → mặt đất).

### Test
- `region.rs`: `reads_one_obj_from_a_combined_region` (record tổng hợp, record cụt bị bỏ), `real_regions_carry_the_baling_and_tangmen_objs` (Ba Lăng 10 obj, ngọc bội template 303 tại 57712,96746 đúng script; Đường Môn 10 obj, **không** có script 传送门).
- `objects.rs`: `object_templates_read_kind_and_life_time_from_obj_data` (303 = 紫烟玉佩/Prop/2400; 6 = Box).
- `listen.rs` (tầng lệnh `command`, dữ liệu thật world 53/25):
  - `obj_command_is_ignored_without_login_or_enter_and_rejects_bad_ids`: chưa login, thiếu/sai tham số, id 0 và id không tồn tại → `fail`; obj của world khác (đứng ở world 25 gọi id ngọc bội) → `fail no_obj`.
  - `tangmen_map_objs_load_from_real_data_and_have_no_portal_instance`: 10 obj Đường Môn id 1..10, không có 传送门; obj có script chưa port → `fail lua`, trạng thái không đổi.
  - `baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time`: dòng `obj` có trong `npcs` đúng tọa độ; xa → `fail too_far` và không ẩn gì; gần → `ok obj`, `event_items["紫烟玉佩"]=1` (lưu vào store), lần thứ hai `fail no_obj` và dòng obj biến khỏi `npcs`; frame 2399 vẫn ẩn, sau 2400 frame hiện lại và nhặt được lần nữa (=2). Kiểm đột biến: đổi `SetPropState` về no-op → test này fail.
  - `baling_task_47_runs_through_the_jade_obj_over_protocol`: chuỗi trọn vẹn bằng giao thức: talk 古老太 (NPC thật từ Region_S) → `choose 0` → task 47 = 1; talk khi chưa có ngọc → không thưởng; `obj` ngọc bội → `紫烟玉佩`=1; talk lại → ngọc bị trừ, `字画`=1, task 47 = 2, lưu store đúng.
  - `obj_runs_return_from_portal_once_with_distance_and_world_checks_over_protocol`: **vật thể portal là tổng hợp** (test tự thêm một `ObjInstance` Box ở world 25 dùng script 传送门1 thật, vì dữ liệu không có instance — lệch ràng buộc “không tự insert”, ghi rõ để khỏi hiểu nhầm là instance thật): `return_pos` đặt sẵn; xa 1000 → `fail too_far`, điểm còn nguyên; gần 150 → `warp 53 50432 100864`, role/store về điểm đó, điểm bị xoá; gọi từ world khác → `fail no_obj`; gọi lần nữa khi điểm đã dùng → no-op (`ok obj`, không warp).
- Client: `mapobj::tests::parses_server_obj_lines`, `picks_the_object_whose_box_holds_the_cursor`.
- E2E thật (binary `gameserver` + DB tạm, ngoài `cargo test`; script ở scratchpad, không commit): đăng ký/tạo nhân vật qua TCP, đặt vị trí cạnh ngọc bội bằng sqlite tạm, `npcs` trả `obj 18 57712 96746 303 prop 紫烟玉佩`, `obj 999999` → `fail no_obj`, `obj 18` → `msg Tìm thấy Tử Yên Ngọc Bội.` + `ok obj`, lần hai `fail no_obj`, `npcs` không còn dòng obj. Log boot: `243 map objects` trên toàn bộ world đã nạp.
- Ảnh client: đã thử `JX_SHOT` (client thật nối server thật, đứng cạnh ngọc bội) nhưng khung chụp ra đen toàn bộ trong môi trường này nên **không dùng làm bằng chứng**; đường server được chứng minh bằng test giao thức và E2E ở trên. Hộp click/sprite obj ở client chưa được kiểm bằng mắt (chỉ unit test logic thuần).

### Giới hạn còn lại
- Portal Đường Môn (và 传送门 các map khác: Nam Nhạc, Thiên Vương, Ba Lăng, Phụng Tường, Nga Mi, Thành Đô) **chưa kích hoạt trong game**: không instance nào ở Region_S đã nạp. Cần nguồn dữ liệu vị trí (ô Region_S còn thiếu trong pak, hoặc server gốc tạo obj lúc chạy) — chưa tìm thấy. Cơ chế `obj` + `ReturnFromPortal` đã sẵn sàng (đã test bằng obj tổng hợp), nên khi có instance chỉ cần dữ liệu.
- Đường Môn: 10 obj có instance nhưng script không có trong repo → `fail lua` (chưa port); Ba Lăng: 9 obj còn lại (bia, rương, cột) chạy được script có sẵn nhưng chưa kiểm nội dung từng cái.
- Trạng thái Box (đóng/mở, `OBJ_BOX_STATE_*`) chưa mô hình hoá: Box chạy script mỗi lần bấm; `SetPropState` chỉ ẩn/hiện `Prop`. Obj rơi (Body/Item/Money), Door, Trap, âm thanh/ánh sáng chưa nạp. `ObjData.Height`/khung hình ảnh dùng frame 0 và hộp click cố định, chưa khớp chính xác từng sprite.

## M-obj-fix — đóng ba CHECK không chặn của verifier M-obj

- `listen.rs`: ẩn/hiện theo `ScriptOutcome.prop_hidden` (SetPropState) chỉ áp cho `ObjKind::Prop`; Box chạy script gọi SetPropState vẫn không bị ẩn. Test mới `box_obj_with_set_prop_state_script_stays_visible` (Box tổng hợp dùng script 玉佩 có `SetPropState()` → `ok obj`, `hidden_until == 0`, vẫn có trong `npcs`, bấm lại vẫn `ok obj`); test ngọc bội Prop hiện có vẫn ẩn 2400 frame.
- `region.rs`: sửa comment layout `KSPObj` cho khớp C++ `SceneDataDef.h` (`i32 template`, `i16 state`, `u16 bioIndex`, `i32 x, y, z`, `char dir`, `bool skipPaint`, `u16 script_len`, tổng 24 byte); không đổi logic parse. Sửa câu layout tương ứng trong `BAO_CAO.md`.
- `lua_vm.rs`: xoá `cb_noop_zero` (không còn đăng ký trong `register_jx_api`/test nào; chỉ còn chuỗi tên trong `scripts/parity/scan.py` và `data/parity/functions.csv` không phải tham chiếu code).
- Gate: xem báo cáo worker; commit **local-only, chưa push**.

## M-obj-portal — kích hoạt hai portal obj của Đường Môn (`传送门1/2`) bằng cách chèn instance vào `Region_S`

- **Phần làm dở của phiên trước**: phiên đầu của lát này bị server restart ngắt sau khi đã chèn 2 bản ghi vào `Region_S` và sửa test; phiên hiện tại tiếp quản, kiểm lại độc lập (python đọc nhị phân + parser repo), giữ nguyên các thay đổi vì đúng phạm vi (2 file dữ liệu + test), chạy test, chụp ảnh, ghi báo cáo. Không sửa code engine/parser.
- **Phương án (C)**: engine gốc chỉ nạp obj từ section 3 của `Region_S` (`KSubWorld::LoadMap` → `KRegion::LoadObject` → `KObjSet::ServerLoadRegionObj` đọc `KSPObj` rồi ghi đè script bằng chuỗi trong instance); không có API Lua tạo obj động (chỉ có `AddNpc`). Loại trừ (A) tìm instance sẵn có: 845 ô server + 932 ô client của Đường Môn trong pak gốc và toàn repo đều 0 instance portal / 0 template 39 tại Đường Môn. Loại trừ (B) tạo lúc chạy: không có API. Còn lại (C) chèn đúng 2 bản ghi `KSPObj` (template 39 `传送点`, `Box`, `\spr\obj\box\transport.spr`, ScriptName rỗng trong ObjData nên script lấy từ instance).
- **Hai portal đã chèn** (template 39, state 0, bioIndex 0, z 0, dir 0, skipPaint 0 — giống 3 instance template 39 có sẵn trong repo; script là chuỗi GBK có NUL, `script_len` gồm NUL):
  - Portal 1 “广场传送门1”: `data/server/maps/西南北区/唐门/唐门/v_163/248_Region_S.dat`, scene `(127376, 167568)`, ô `(12,20)` của Region (248,163), script `\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门1.lua`. Cùng file đã có biển chỉ đường (template 5, giữ nguyên). Khác ô spawn `(127424,167520)` = ô `(14,19)`.
  - Portal 2 “后门传送门2”: `…/唐门/v_179/219_Region_S.dat`, scene `(112560, 184208)`, ô `(13,28)` của Region (219,179), script `…-传送门2.lua`. File này trước đó không có obj nào (section 3 rỗng, 0 byte) nên section 3 mới là `12 + 93` byte.
  - Cả hai ô có byte obstacle = 0 (đi được) và không phải ô trap (file 219 không có trap).
- **Kiểm toàn vẹn section**: python dựng lại file bằng bảng offset (đọc `u32 count` + `count×(offset,length)`, ghép tuần tự) và so với bản HEAD: section 0 (obstacle 2048 B), 1 (trap), 2 (NPC), 4, 5 giống HEAD từng byte; section 3 chỉ tăng đúng một bản ghi (header `count` 1→2 và 0→1, bản ghi cũ giữ nguyên); dựng lại cả file từ các section khớp từng byte với file mới và file cũ. `git status` chỉ có đúng 2 file dữ liệu này đổi trong `data/`. Sprite `transport.spr` đã có sẵn ở `data/client/Spr/obj/box/transport.spr` nên không trích thêm.
- **Test** (tất cả xanh):
  - `region::tests::real_regions_carry_the_baling_and_tangmen_objs`: Đường Môn 12 obj, đúng 2 instance 传送门, template 39, đúng tọa độ/script, ô đi được và không phải trap.
  - `region::tests::tangmen_portal_region_files_keep_every_other_section_and_only_grow_the_obj_section`: bảng độ dài section `[2048,84,0,93+p1,0,0]` / `[2048,0,0,12+p2,0,0]`, tổng kích thước tăng đúng bằng bản ghi, parser đọc 2 và 1 obj.
  - `listen::tests::tangmen_map_objs_load_from_real_data_including_the_two_portal_instances`: world 25 nạp 12 obj, id 1..12, 2 portal.
  - `listen::tests::real_tangmen_portal_objs_return_to_the_saved_point_once_over_protocol` (thay test portal tổng hợp cũ bằng instance thật): với từng portal (1 rồi 2), `return_pos` đặt lại `(53,50432,100864)` trước mỗi lượt; xa 1000 → `fail too_far`, điểm còn nguyên; gần 150 → `warp 53 50432 100864` + `ok obj`, role về Ba Lăng, `return_pos` bị xoá, store lưu đúng; `obj <id>` lần nữa → `fail no_obj` (khác world); quay lại world 25 gọi lại → không `warp` (điểm đã dùng hết). Hồi quy: ngọc bội/task 47 (`baling_jade_obj_…`, `baling_task_47_…`) và `obj_command_is_ignored_…` xanh.
- **Ảnh client**: `out/shots/m2-tangmen-portal.png` (local, `out/` gitignore, 800×600). Client thật + server tạm (`JX_DEV=1 JX_DB_PATH=<tạm>` cổng 0; tài khoản/nhân vật tạo qua giao thức, rồi đặt `world=25 x=127424 y=167520 level=10` trong DB tạm): `JX_WINDOW=800x600 JX_SHOT=… JX_AUTOLOGIN=<acct>:<pass> ./target/debug/client data/client 127.0.0.1:<cổng>`. Màn hình không khoá nên chụp trực tiếp, không dùng hook offscreen, `main.rs` không bị sửa. Ảnh thấy bệ đá có vòng phát sáng xanh (sprite `transport.spr`) cạnh nhân vật, minimap `Đường Môn`, log server `245 map objects` (243 + 2), log client không có `missing sprite`. Bấm chuột vào portal bằng tay chưa được thực hiện trong ảnh (đường click đã có từ M-obj và test lệnh `obj` ở trên chứng minh phía server).
- **Giới hạn đúng phạm vi**: nhãn tên obj hiển thị `传送点` (chữ Hán) vì tên đến thẳng từ `ObjData.txt` qua dòng `obj … <tên>` của server, không đi qua overlay; không mở rộng dịch tên template trong lát này (tương tự nhãn `告示牌3` bên cạnh). Chỉ Đường Môn được chèn instance; portal các map khác (Nam Nhạc, Thiên Vương, Ba Lăng, Phụng Tường, Nga Mi, Thành Đô) vẫn chưa có instance.
- Gate/commit: local-only, chưa push.

## M-obj-portal — kích hoạt hai portal obj của Đường Môn (传送门1/2) bằng instance thật trong `Region_S`

### Bằng chứng nguồn và phương án
- Kết luận nghiên cứu (phương án C): engine gốc chỉ nạp obj từ section 3 của `Region_S`, không có API Lua tạo obj động, và quét dữ liệu thật cho 0 instance 传送门 ⇒ cách duy nhất là chèn bản ghi obj vào `Region_S` của repo (cùng mô hình T2-2c với NPC). Kiểm lại: `KSPObj` trong `SceneDataDef.h` gốc = `int nTemplateID`(0), `short nState`(4), `ushort nBioIndex`(6), `KTriDimensionCoord Pos` 3×int (8/12/16), `char nDir`(20), `bool bSkipPaint`(21), `ushort nScriptNameLen`(22), rồi chuỗi script — 24 byte cố định, khớp `region.rs::objs_in_region` (không sửa parser; parser đọc đúng bản ghi mới).
- Mẫu bản ghi sống của template 39 (3 instance toàn repo: Võ Đang `井底迷宫`, Thiên Vương `洞庭湖底山洞1/2`): `state=0, bioIndex=0, z=0, dir=0, skipPaint=0`, `script_len` **gồm NUL kết thúc** (ví dụ 59/66). Bản ghi mới theo đúng mẫu đó. Template 39 = `传送点`, `Kind=Box`, ảnh `\spr\obj\box\transport.spr`, `ScriptName` rỗng (script lấy từ instance).
- Hai script `西南北区-唐门-传送门1.lua` (“广场传送门1”) / `…传送门2.lua` (“后门传送门2”) đã có từ M2.2; kiểm lại, thân chỉ gọi `ReturnFromPortal()`, **không sửa**.

### Hai portal đã chèn (tất cả world 25, template 39, state 0, dir 0)
| portal | file region (repo) | (x, y) scene | ô trong region | script |
|---|---|---|---|---|
| 1 “广场” | `v_163/248_Region_S.dat` (2277→2358 byte, +81; section 3 từ 93→174) | (127376, 167568) | (12, 20) | `\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门1.lua` |
| 2 “后门” | `v_179/219_Region_S.dat` (2100→2193 byte, +93; section 3 rỗng→93, header 12 + record 81) | (112560, 184208) | (13, 28) | `\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门2.lua` |

- Lý do chọn vị trí (tự suy từ dữ liệu, không lấy từ gợi ý): portal 1 cách điểm spawn (127424,167520) 48×48 đơn vị, **khác ô spawn (14,19) và khác ô biển chỉ đường (5,19)**, ô đi được, không phải ô trap (cụm trap 3087351364 ở góc dưới phải). Portal 2 nằm cạnh cụm trap cổng ra Thành Đô (tid 1688369251, x 112576–112896, y 184096–184960), cách khoảng 180–240 đơn vị, ô đi được, không trap, ở vùng đất bằng trong region (219,179) (region này trước không có trap/obj).
- Cách chèn/kiểm toàn vẹn (script Python ngoài repo, scratchpad, không commit): tách section → với file 248 tăng count 1→2 và nối bản ghi vào cuối section 3; với file 219 dựng section 3 mới (`count=1` + 8 byte 0 + bản ghi) → dựng lại offset tuần tự. Trước khi ghi: **17109/17109 file `Region_S` trong repo dựng lại giống từng byte** (round-trip). Sau khi ghi, so với `git show HEAD:<file>`: các section 0 (vật cản), 1 (trap), 2 (NPC), 4, 5 **bằng từng byte** ở cả hai file; ở file 248 bản ghi obj cũ (告示牌1) giữ nguyên và đứng đầu; chỉ `git status` hai file `.dat` đổi, mọi region khác không đụng.
- Sprite client: `data/client/Spr/obj/box/transport.spr` **đã có sẵn và đã tracked** trong repo ⇒ không trích thêm (0 file). Client render theo `ObjData.ImageName` như obj khác; không sửa code client.

### Test
- `region::tests::real_regions_carry_the_baling_and_tangmen_objs` (cập nhật): Đường Môn 10→**12** obj; đúng 2 instance 传送门, template 39, `dir=0`, tọa độ/script như bảng, ô đi được theo lưới vật cản thật, không phải ô trap.
- `region::tests::tangmen_portal_region_files_keep_every_other_section_and_only_grow_the_obj_section` (mới): độ dài section `[2048, 84, 0, 93+p1, 0, 0]` và `[2048, 0, 0, 12+p2, 0, 0]`, kích thước file, số obj đọc lại 2/1.
- `listen::tests::tangmen_map_objs_load_from_real_data_including_the_two_portal_instances` (đổi từ `…have_no_portal_instance`): 12 obj, id 1..=12, obj chưa port vẫn `fail lua`.
- `listen::tests::real_tangmen_portal_objs_return_to_the_saved_point_once_over_protocol` (thay test obj tổng hợp; **instance thật** nạp qua `boot` → `load_map` → `build_objs`, không tự insert): với từng portal 1/2, nhân vật có `return_pos = (53,50432,100864)` đặt tại tọa độ portal (+1000) → `fail too_far`, điểm còn nguyên; +150 → `warp 53 50432 100864` + `ok obj`, role/store về Ba Lăng và điểm bị xoá; lần hai (đã ở world 53) `fail no_obj`; quay lại world 25 gọi tiếp → `ok obj` nhưng không warp (điểm đã dùng).
- E2E binary thật (`gameserver` + DB tạm, TCP; script scratchpad): `npcs` liệt kê `obj 148 127376 167568 39 box 传送点` và `obj 144 112560 184208 39 box 传送点`; cho từng portal xa 1000 → `fail too_far`; gần → `warp 53 50432 100864`, DB `(53,50432,100864, return 0,0,0)`; gọi lại `fail no_obj`.
- Hồi quy: các nhóm `obj`/`tangmen`/`portal`/ngọc bội task 47 xanh (xem Gate).

### Ảnh client
- `out/shots/m2-tangmen-portal.png` (local, `out/` gitignore): nhân vật lv10 đứng cạnh portal ở quảng trường Đường Môn, thấy sprite `transport.spr` (bệ đá có vòng sáng xanh) và nhãn `传送点`; Cách làm: server tạm + DB tạm (vị trí đặt sẵn trong DB tạm cạnh portal), `JX_WINDOW=800x600 JX_SHOT=… JX_AUTOLOGIN=… ./target/debug/client data/client 127.0.0.1:<cổng>`; log client không có `missing sprite`.
- **Giới hạn**: nhãn `传送点` (và `告示牌3` cạnh đó) là **chữ Hán**: tên obj gửi qua dòng `obj … <name>` lấy thẳng từ `ObjData.txt`, đường này không qua overlay Việt. Không mở rộng dịch tên template trong lát này.

### Gate
- `~/harness/gates/verify.sh .` PASS (bước riêng, trước commit); vì gate lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp: mọi nhóm `ok`, 0 failed (gameserver 150, jx-data 96, giao thức 11, còn lại 7/2/1/14/10).
- Commit **local-only, chưa push**.

## T2-4a — nạp world 1 (凤翔 / Phượng Tường) và region world 101 (稻香村 / Đạo Hương) để xa phu các trạm đã nạp tới được nơi thật

### Kiểm kê điểm đến (trước lát)

- Nguồn: `Station.txt`, `Wharf.txt`, `StationPrice.txt`, `WharfPrice.txt`, `Station.lua` (`StationFun` cắt 6 mục đầu có giá > 0 từ trạm hiện tại; `WharfFun` không cắt), 6 xa phu + 4 thuyền phu đã có script: Ba Lăng (10), Nam Nhạc (11), Giang Tân (8), Thành Đô (2), Tương Dương (5), Dương Châu (6). Boot thật trước lát (DB tạm, cổng 0): `worlds 58 listed, 54 loaded`, `loaded 52 maps, 17109 cells, 17419 npcs`, `lua files 877`.
- Đích menu chưa tới được: **world 1** 凤翔府 (từ Giang Tân 300, Thành Đô 200, Tương Dương 300, Dương Châu 400; điểm đáp `1557,3112`), **world 37** 汴京府 (Giang Tân 400, Thành Đô 300, Tương Dương 200, Dương Châu 300; thuộc lát T2-4b riêng) và **world 101** 稻香村 (Thành Đô 500, Tương Dương 100, Dương Châu 100; điểm đáp `1621,3104`): world 101 đã có slot `World44=101`, trạng thái `Loaded` nhưng boot ghi `world 101  0 cells  0 npcs`, `no playable spawn` vì repo thiếu thư mục region server ⇒ `NewWorld` hoàn tiền.
- Bến thuyền: bến 凤翔 và 汴京 chỉ nối với nhau (400); không bến nào của trạm đã nạp liệt kê chúng; 青螺岛/天王帮 giá `-1` mọi tuyến ⇒ không phát sinh đích.
- **朱仙镇 (100) và 永乐镇 (99) không hiện trên menu nào của trạm đã nạp**: `StationFun` chỉ lấy 6 mục đầu theo id và hai trạm này luôn đứng sau 6 mục đó (ví dụ Thành Đô: 凤翔, 汴京, 襄阳, 扬州, 江津村, 稻香村). Ngoài phạm vi, không nạp.
- **龙泉村 (Long Tuyền, trạm id 12) là lỗi dữ liệu gốc, không thiếu map**: dòng `Station.txt` là `12<TAB>龙泉村<TAB>0<TAB><TAB><TAB><TAB>` (`COUNT=0`, cả 4 cột `SECT` trống); `GetStationPos` không trả giá trị nên `NewWorld(nil,nil,nil)` thất bại và tiền ứng được hoàn. Menu Ba Lăng vẫn liệt kê “Long Tuyền Thôn[300lượng]” rồi hoàn tiền đúng như dữ liệu gốc. Không sửa `Station.txt`, hồ sơ đóng.
- **Sửa câu sai của M4.2**: bảng M4.2 và đoạn M4.2b từng ghi 稻香村 (101) và 朱仙镇 (100) là “đi được / đã nạp”; thực tế world 100 và 101 chỉ có slot, 0 cells nên hoàn tiền. Đã sửa ba chỗ trong mục M4.2 và M4.2b (chỉ các câu đó). Sau T2-4a: 稻香村 đi được thật từ Tương Dương/Dương Châu/Thành Đô; 朱仙镇 vẫn không hiện trên menu nào của trạm đã nạp và world 100 vẫn 0 cells.

### Duyệt quy mô

- Kê khai ban đầu cả 3 map (1, 37, 101) ≈ 7.630 file/≈ 51 MB vượt ngưỡng ~6.000 file ⇒ dừng ở kê khai; orchestrator duyệt chia lát: T2-4a = world 101 + world 1 (≈ 3.826 file/≈ 29 MB theo kê khai), world 37 để T2-4b.
- Thực tế thi công nhỏ hơn: client của 稻香村 **đã có đủ 943 `Region_C` được git theo dõi** từ đợt export đầu (`7183c4e89`), nên 101 chỉ thiếu phía server. Cả 943 file đó giữ nguyên, không ghi đè (693/943 khác bản “pak đầu tiên thắng” của `maps.pak`, ví dụ `v_084/089_Region_C.dat` 5.248 B ở repo so với 3.200 B ở pak; không đổi, vì repo là bản đã duyệt và client chạy tốt trên đó, ảnh dưới đây xác nhận).

### Đường dẫn và rect (kiểm, không đoán)

- `MapList.ini` cả server lẫn client: `1=西北南区\凤翔`, `101=中原南区\稻香村` khớp bản gốc ⇒ **không sửa MapList**. `.wor` có thật trong cả hai pak: `\maps\西北南区\凤翔.wor` (server 280 B, client 284 B) và `\maps\中原南区\稻香村.wor` (282/284 B).
- Hai `.wor` của 凤翔 khác nhau: server `event=凤翔府`, `rect=73,84,121,114` (49×31 = 1519 ô); client `event=中原南区`, `rect=72,82,121,114` (50×33 = 1650 ô); mỗi phía dùng file của chính nó. 稻香村: server `rect=80,84,120,109` (41×26 = 1066 ô), `.wor` repo khác `.wor` pak đúng một dòng `event=` (`中原南区` ở repo, `稻香村` ở pak) ⇒ **giữ bản repo, không ghi đè** (diff đúng 1 dòng, đã kiểm). Cả hai không `IsInDoor` (ngoài trời). Lá thư mục `凤翔`/`稻香村` không trùng lá với map đã nạp khác.

### Kê khai và trích (tool `ext3` ngoài repo, dựa trên `crates/jx-pak`, chỉ đọc hai pak; `scan <root> <package.ini> <base> S|C x0 y0 x1 y1 [out]` và `get`, đường dẫn GBK + `file_name_to_id`, pak đầu trong `package.ini` thắng như `KPakList`)

| Map | Nhóm | Rect | File | Dung lượng |
|---|---|---|---|---|
| 101 稻香村 | Server Region_S (`data/server/maps/中原南区/稻香村/v_<y>/<x>_Region_S.dat`) | `80,84,120,109`, pak có 708/1066 ô | 708 | 1.502.869 B |
| 101 | Client Region_C | repo đã có 943/943 | 0 (giữ nguyên) | 0 |
| 101 | Client sprite | 245 tên ground, 244 có trong pak: 12 giống hệt, 232 khác (giữ bản repo), 0 mới | 0 | 0 |
| 1 凤翔 | Server `.wor` + Region_S (`data/server/maps/西北南区/凤翔*`) | `73,84,121,114`, pak có 1031/1519 ô | 1 + 1031 | 280 + 2.251.315 B |
| 1 | Client `.wor` + Region_C | `72,82,121,114`, pak có 1066/1650 ô | 1 + 1066 | 284 + 6.908.134 B |
| 1 | Client sprite (`pak-export ground` trên Region_C đã trích) | 269 tên, 268 có trong pak (thiếu 1 như các lát trước): 20 giống hệt, 173 khác (giữ bản repo), **75 mới** (74 ở `游戏资源/...`, 1 ở `mapKT/block_130_id91496584.spr`, tên do đúng một Region_C tham chiếu) | 75 | 12.106.995 B |
| 1 | Minimap | `data/client/maps/西北南区/凤翔24.jpg` đã có trong repo | 0 (giữ nguyên) | 0 |
| **Tổng** | | | **2882 file** (+ `WorldSet.ini` sửa, 0 `MapList.ini`) | **22.769.877 B ≈ 22,8 MB** (server 1740 file/3.754.464 B, client 1142 file/19.015.413 B) |

- Quét viền rộng (0,0..160,160), không trích ô ngoài rect: 凤翔 server 1032 và client 1067 (mỗi phía **1 ô ngoài rect** client/server tương ứng); 稻香村 server 709 (**1 ô ngoài rect**) và client 946 (**3 ô ngoài rect** so với rect `80,84,120,109`). Điểm đến 凤翔 `NewWorld(1, 1557, 3112)` → `(49824, 99584)`, 稻香村 `(1621, 3104)` → `(51872, 99328)`: ô đi được kiểm bằng `jx_data::is_blocked` trong test.
- Hai `Region_S` 凤翔/稻香村 trước lát không tồn tại trong repo (thư mục `data/server/maps/西北南区` chưa có, `稻香村/` chưa có); `cp -n`/kiểm tồn tại bảo đảm không ghi đè.

### WorldSet / boot

- `data/server/maps/WorldSet.ini`: thêm `World58=1` (slot 58 ngay sau `World57=161`; CRLF và dòng trống cuối giữ nguyên), `Count` 58 → 59. **Không** thêm slot cho 101 (đã là `World44=101`). Slot hiện tại tự kiểm: cuối file đúng `World57=161` + dòng trống trước khi sửa.
- Boot thật sau lát (DB tạm, cổng 0, đọc từ log): `worlds 59 listed, 55 loaded`; `ok  world   1  slot 58  1519 regions  indoor=false  西北南区\凤翔`; `world 101  708 cells  893 npcs`; `world   1  1031 cells  1409 npcs`; `loaded 54 maps, 18848 cells, 19721 npcs` (17109 + 708 + 1031 = 18848; 17419 + 893 + 1409 = 19721 khớp); `lua files 877`. Slot loaded +1 (world 1), map nạp thật +2 (world 101 và world 1). Số lấy từ log boot thật.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 59 slot, 55 loaded, thêm khẳng định world 1 và 101 `Loaded`.
- `lua_vm::tests::real_station_menus_reach_phuong_tuong_and_dao_huong_on_real_maps`: nạp map thật (`region::load_map`, `cells > 0`) cho world 1, 101, 11, 78, 80, 20; 5 ca chạy script xa phu thật: Thành Đô → “Phượng Tường Phủ[200lượng]”, Giang Tân → “Phượng Tường Phủ[300lượng]”, Tương Dương → “Đạo Hương Thôn[100lượng]”, Dương Châu → “Đạo Hương Thôn[100lượng]”, Thành Đô → “Đạo Hương Thôn[500lượng]”; mỗi ca `warped == (đích, x*32, y*32)`, vị trí đúng, tiền đúng giá (1000 − giá), ô đích đi được; ca đối chứng gỡ world đích khỏi tập nạp ⇒ không warp, tiền hoàn.
- `tests/protocol_persistence.rs` (binary gameserver thật qua TCP, không `JX_DEV`, NPC xa phu thật nạp từ map): `chengdu_driver_takes_the_player_to_fengxiang_for_200_over_protocol` (`talk` xa phu Thành Đô thật → “Những thành thị đã đi qua” → “Phượng Tường Phủ[200lượng]” ⇒ đúng một dòng `warp 1 49824 99584`, tiền 1000 → 800) và `xiangyang_driver_takes_the_player_to_daoxiang_for_100_over_protocol` (xa phu Tương Dương thật → “Thành đã đi qua” → “Đạo Hương Thôn[100lượng]” ⇒ đúng một `warp 101 51872 99328`, tiền 1000 → 900). Cả hai sau `logout` đọc DB: world/x/y mới, tiền đúng, `faction` và `rev_world`/`rev_index` **giữ nguyên** như trước chuyến; `login` + `selectchar` lại vẫn ở điểm đến.
- Fail-trước, từng nguyên nhân chạy riêng trên bản `git archive` của `a358619bd` (bản không sửa: unit 1/1, giao thức 2/2 xanh): (a) chỉ gỡ `World58=1` ⇒ unit test rớt `world 1 missing from WorldSet`, test giao thức Phượng Tường rớt với `msg Bản đồ 1 chưa được tải…`, test Đạo Hương vẫn xanh; (b) chỉ gỡ thư mục `data/server/maps/中原南区/稻香村` ⇒ unit test rớt `world 101 has no Region_S`, test giao thức Đạo Hương rớt với `msg Bản đồ 101 chưa được tải…`, test Phượng Tường vẫn xanh.
- Minimap: `bins/client/src/minimap.rs` thêm lá thật `凤翔` → **`Phượng Tường`** (khoá theo lá, không trùng lá map đã nạp khác; chọn dạng ngắn như `扬州` → `Dương Châu`, bỏ “Phủ”; chính tả “Phượng” khớp `overlay.tsv` “Phượng Tường Phủ” — lệch với “Phụng Tường” viết trong yêu cầu giao việc, nên nhất quán với overlay đã có). `稻香村` → `Đạo Hương Thôn` đã có sẵn từ lát M2.5-client, giữ nguyên. `display_map_name_covers_loaded_tier1_maps` thêm ca `1` (`西北南区/凤翔`) và `101` (`中原南区/稻香村`), khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Qua giao thức thật (server `JX_DEV=1`, `JX_DB_PATH` file tạm, cổng 0, script Python ngoài repo): tài khoản + nhân vật `Hero`; DB tạm đặt cạnh xa phu Thành Đô (11, `102176,166144`)/Tương Dương (78, `50944,108064`), `level=10`, `cash=1000`; `talk` → `choose` → server trả `warp 1 49824 99584` (cash 800) và `warp 101 51872 99328` (cash 900).
- Ảnh (local, `out/` gitignore, 800×600): `out/shots/m2-fengxiang.png` — nhân vật `Hero` ở điểm đến Phượng Tường cạnh xa phu `车夫` và `驿官`, đường lát đá, mái ngói, nhà gỗ treo đèn lồng đỏ; minimap nhãn **`Phượng Tường`**, toạ độ `498, 995`; terrain không vỡ. `out/shots/m2-daohuong.png` — Đạo Hương: đường sỏi, xa phu và ngựa, cây ăn quả, hàng rào; nhãn **`Đạo Hương Thôn`**, toạ độ `518, 993`. Log client 0 dòng `missing sprite`, 0 `panic`; minimap jpg nạp `1632x1056` (凤翔) và `1312x832` (稻香村), pathfind nạp 1035 và 743 lưới vật cản.
- Cách chụp: màn hình máy khoá nên `JX_SHOT` mặc định ra ảnh đen; dùng hook offscreen tạm trong `bins/client/src/main.rs` (camera `RenderTarget::Image` + `IsDefaultUiCamera`, env `JX_OFFSCREEN`, chụp sau 6 s theo đồng hồ thực), rồi khôi phục `main.rs` bằng `git checkout` (`cmp` với bản lưu khớp) — hook không nằm trong commit.

### Sửa tài liệu

- `BAO_CAO.md`: ba câu sai ở M4.2/M4.2b (nêu trên) và mục này. `HANDOFF.md`: cấu trúc `data/server` 58/54/52 → **59/55/54** (theo boot thật), thêm `1 Phượng Tường` vào danh sách map đã nạp, ghi chú world 101 đã có region server, tên Việt minimap, và câu giới hạn về đích chưa nạp.

### Phạm vi / lát sau

- Không đụng DB thật, `accounts.txt`, binary server clone; không sửa script/engine/overlay/`Station.txt`/MapList; không nạp script NPC/trap trong 凤翔/稻香村. Phần còn lại: **world 37 汴京** (T2-4b, ≈ 3.804 file/≈ 22 MB theo kê khai), world 100 (朱仙镇) vẫn 0 cells và không hiện trên menu nào. Commit **local-only, chưa push**.

### Gate (T2-4a)

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); vì gate lấy mã thoát của `tail`, đã chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (client 96, gameserver 151, giao thức 13, 7, 2, 1, 14, 10).

## T2-4b — nạp world 37 (汴京 / Biện Kinh) để xa phu các trạm đã nạp tới được Biện Kinh thật

### Kê khai (trước khi trích hàng loạt vào repo)

- Đường dẫn: `MapList.ini` repo (cả `data/server/settings` lẫn `data/client/settings`) dòng `37=中原北区\汴京\汴京` (GBK, CRLF); hai pak nguồn (`server clone/server1/pak/maps.pak` và `Client_VLTK/data/maps.pak`, theo `package.ini` mỗi bên) có đúng `\maps\中原北区\汴京\汴京.wor`: server 303 B, client 305 B. Đường dẫn khớp bản gốc ⇒ **không sửa MapList**.
- `.wor` hai phía: `rect=68,71,140,121` **giống hệt nhau** (73×51 = 3723 ô), `event=中原北区` ở **cả hai phía**, `IsInDoor=0` (ngoài trời); khác nhau chỉ ở thứ tự dòng/khoảng trắng (server có `IsInDoor` trong `[MAIN]` trước `verson`, client để cuối `[MAIN]` kèm dòng trống), không khác giá trị ⇒ mỗi phía dùng file của chính nó.
- Đếm từ index pak trước khi trích: server `Region_S` 1816/3723 ô, 3.968.186 B; client `Region_C` 1959/3723 ô, 13.980.739 B. Dải ô ngoài rect (quét 0..200 × 0..200): server **2** ô (x 120–121, y 122; 4.200 B), client **9** ô (3 ô x 1–37 y 111–160, 1 ô x 107 y 12, 5 ô x 92–121 y 122–189; 814.474 B) ⇒ không trích.
- Sprite ground (`pak-export ground` build từ source, xuất ra thư mục tạm): 228 tên, 227 có trong pak (thiếu `\system\spr\RegionTileDefault.spr`, như các lát trước): 28 giống hệt repo, 182 khác (giữ bản repo), **17 mới** (1.812.403 B). Con số 27 mới ở bản kiểm kê T2-4 là ước lượng trước T2-4a; T2-4a đã nạp sẵn một phần sprite dùng chung.
- Minimap: repo đã có `data/client/maps/中原北区/汴京/汴京24.jpg` (1.684.833 B, 2336×1664, md5 `69a3012d…`, đúng vị trí `load_map_jpg` = `<cha>/<lá>24.jpg`); pak có bản khác (1.108.015 B, md5 `6c312a8f…`, cùng kích thước 2336×1664) ⇒ **giữ bản repo, không ghi đè**.
- Ô đích trạm 汴京府 (`Station.txt` id 4 `37, 1598, 3000`): `NewWorld(37, 1598, 3000)` → `(51136, 96000)`; ô thuộc Region `099/v_093` nằm trong rect. Server và client đều có Region cho ô này (kiểm sau khi trích, mục Test).
- Kết quả dự kiến: server 1 `.wor` + 1816 `Region_S` (3.968.489 B), client 1 `.wor` + 1959 `Region_C` + 17 sprite mới (≈ 15.793.447 B); tổng 3.794 file ≈ 19,8 MB, dưới ngưỡng ~6.000 file nên không cần chia thêm.
- Tái lập: crate cargo phụ `ext3` ngoài repo (phụ thuộc `crates/jx-pak` theo đường dẫn), lệnh `get <root> <package.ini> <vpath> <out>` và `scan <root> <package.ini> <base> S|C x0 y0 x1 y1 [out]`, `base=\maps\中原北区\汴京\汴京`, đường dẫn mã hoá GBK + `file_name_to_id`; sprite bằng `target/debug/pak-export --root Client_VLTK --out <thư mục tạm có client/maps/中原北区/汴京/汴京> ground`, chỉ chép file **chưa có** trong repo (`cp -n`).

### Trích và thay đổi dữ liệu

| Nhóm | Đích trong repo | File | Dung lượng |
|---|---|---|---|
| Server `.wor` + `Region_S` | `data/server/maps/中原北区/汴京/汴京.wor` + `汴京/v_<y>/<x>_Region_S.dat`, rect `68,71,140,121` (pak có 1816/3723 ô) | 1 + 1816 | 303 + 3.968.186 B |
| Client `.wor` + `Region_C` | `data/client/maps/中原北区/汴京/汴京.wor` + `汴京/v_<y>/<x>_Region_C.dat` (pak có 1959/3723 ô) | 1 + 1959 | 305 + 13.980.739 B |
| Client sprite mới | 17 tên ground chưa có trong repo (`游戏资源/…`), 28 giống hệt và 182 khác (giữ bản repo) | 17 | 1.812.403 B |
| Minimap | `汴京24.jpg` đã có, khác bản pak (1.684.833 B so với 1.108.015 B, cùng 2336×1664) ⇒ giữ bản repo | 0 | 0 |
| **Tổng** | | **3.794 file** (server 1817, client 1977), `git status` đếm đúng 3.794 file mới | **19.761.936 B ≈ 19,8 MB** (server 3.968.489 B, client 15.793.447 B) |

- Thư mục đích trước lát: server `data/server/maps/中原北区/汴京` chưa tồn tại; client chỉ có bốn jpg minimap (`汴京24.jpg`, `铁塔迷宫1/2/324.jpg`). Chép bằng `cp -n`, không ghi đè file nào. Không đụng `Region_S/Region_C` của map khác, MapList, script, overlay, `Station.txt`.
- **MapList không sửa**: dòng 37 cả hai bản (`data/server/settings`, `data/client/settings`) đã là `37=中原北区\汴京\汴京`, khớp đường dẫn `.wor` thật trong cả hai pak (xác minh bằng `ext3 get` ở kê khai).
- `data/server/maps/WorldSet.ini`: thêm `World59=37` ngay sau `World58=1` (tự kiểm: cuối file đúng `World58=1` + dòng trống; CRLF giữ nguyên), `Count` 59 → 60. Chỉ có đúng một slot giá trị 37.
- Boot thật (`JX_DB_PATH` file tạm, cổng 0, log boot): `worlds 60 listed, 56 loaded`; `ok  world  37  slot 59  3723 regions  indoor=false  中原北区\汴京\汴京`; `world  37  1816 cells  3098 npcs`; `loaded 55 maps, 20664 cells, 22819 npcs` (18.848 + 1.816 = 20.664 ô; 19.721 + 3.098 = 22.819 NPC, khớp với số ô/NPC thật của log chứ không suy cộng); `lua files 877`. Slot loaded +1 và map nạp thật +1 so với T2-4a (59/55/54). Không nạp thêm script/NPC của Biện Kinh ngoài những gì boot tự đọc từ `Region_S`.

### Test

- `boots_the_gameserver_tree` (`bins/gameserver/src/main.rs`): 60 slot, 56 loaded, thêm khẳng định world 37 `Loaded` (cùng nhóm 109/186/16/161/1/101).
- `lua_vm::tests::real_station_menus_reach_bien_kinh_on_the_real_map`: nạp map thật (`region::load_map`, `cells > 0`) cho world 37, 11, 78, 80, 20; điểm đáp lấy từ bảng `TravelTables` đã nạp (`station_pos(4, 0)` = `(37, 1598, 3000)`, khẳng định đúng bằng `Station.txt`, không số đoán); 4 ca chạy script xa phu thật: Tương Dương → “Biện Kinh Phủ[200lượng]”, Giang Tân → […400…], Thành Đô → […300…], Dương Châu → […300…]; mỗi ca `warped == (37, 1598×32, 3000×32)`, vị trí đúng, tiền đúng giá (1000 − giá), ô đích đi được qua `jx_data::is_blocked` trên Region_S thật; ca đối chứng gỡ world 37 khỏi tập nạp ⇒ không warp, tiền hoàn.
- `tests/protocol_persistence.rs` (binary gameserver thật qua TCP, không `JX_DEV`; NPC xa phu thật nạp từ map): `xiangyang_driver_takes_the_player_to_bien_kinh_for_200_over_protocol` (xa phu Tương Dương → “Thành đã đi qua” → “Biện Kinh Phủ[200lượng]”) và `jiangjin_driver_takes_the_player_to_bien_kinh_for_400_over_protocol` (xa phu Giang Tân thật tại `3450,6106`, “Thành đã đi qua” → “Biện Kinh Phủ[400lượng]”). Mỗi ca: đúng một dòng `warp 37 51136 96000`, tiền 1000 → 800/600; sau `logout` đọc DB: world/x/y mới, tiền đúng, `faction` và `rev_world`/`rev_index` giữ nguyên; `login` + `selectchar` lại vẫn ở Biện Kinh và `npcs` quanh điểm đáp không rỗng.
- Fail-trước (rồi khôi phục, `cmp` khớp): dùng `WorldSet.ini` bản HEAD (không có `World59=37`) ⇒ `boots_the_gameserver_tree` rớt `left: 59 right: 60`, unit test warp rớt `world 37 missing from WorldSet`, cả hai test giao thức rớt vì không có `warp` mà có `msg Bản đồ 37 chưa được tải, tạm ở lại bản đồ hiện tại.` (tiền vẫn 1000). Khôi phục thì xanh.
- Hồi quy: các test trạm cũ (`real_station_menus_reach_phuong_tuong_and_dao_huong_on_real_maps`, `chengdu_driver_takes_the_player_to_fengxiang…`, `xiangyang_driver_takes_the_player_to_daoxiang…`, ba test Thành Đô/Giang Tân/Ba Lăng) không đổi kỳ vọng; chỉ số đếm boot (59 → 60, 55 → 56) đổi. Đã chạy cả nhóm giao thức 15/15.
- Minimap: `bins/client/src/minimap.rs` thêm lá thật `汴京` → **`Biện Kinh`** (khoá theo lá; lá `汴京` chỉ ứng với world 37 trong `MapList.ini`, không trùng lá map đã nạp khác; các map con `铁塔迷宫N` có lá khác nên không bị ảnh hưởng). `display_map_name_covers_loaded_tier1_maps` thêm ca `37` (`中原北区/汴京/汴京`), khẳng định không còn chữ Hán.

### Warp qua giao thức thật + ảnh client

- Server `JX_DEV=1`, `JX_DB_PATH` file tạm, cổng 0, script Python ngoài repo: tài khoản + nhân vật `Hero`, DB tạm đặt cạnh xa phu Tương Dương (`50944,108064`), `level=10`, `cash=1000`; `talk` → `choose` → server trả `warp 37 51136 96000`, DB sau `logout` = `(37, 51136, 96000, cash 800)`. Client đăng nhập lại bằng `JX_AUTOLOGIN` vào đúng điểm đáp đó.
- Ảnh (local, `out/` gitignore, 800×600): `out/shots/m2-bianjing.png` — nhân vật `Hero` ở trạm Biện Kinh, cạnh xa phu `车夫` và `驿官`, đường lát đá, mái ngói, đèn lồng đỏ, cây; minimap nhãn **`Biện Kinh`**, toạ độ `511, 960`; terrain không vỡ. Log client: 0 dòng `missing sprite`, 0 `panic`; minimap jpg nạp `2336x1664`, pathfind nạp 1823 lưới vật cản.
- Cách chụp: màn hình khoá nên `JX_SHOT` mặc định ra ảnh đen (8.742 B, kiểm lần đầu); dùng hook offscreen tạm trong `bins/client/src/main.rs` (camera `RenderTarget::Image` + `IsDefaultUiCamera`, env `JX_OFFSCREEN`, `Screenshot::image`), rồi khôi phục `main.rs` (`cmp` với bản lưu khớp, `git diff` rỗng) — hook không nằm trong commit.

### Sửa tài liệu

- `HANDOFF.md`: cấu trúc `data/server` 59/55/54 → **60/56/55** (theo boot thật), thêm `37 Biện Kinh (T2-4b)` vào danh sách map đã nạp, tên Việt minimap thêm Biện Kinh, và câu điểm đến xa phu: Biện Kinh không còn “chưa nạp”, ghi giá bốn trạm. Các câu lịch sử “汴京 (37) chưa nạp ⇒ hoàn tiền” trong M4.2/M4.2b và T2-4a của mục này giữ nguyên làm lịch sử của từng lát.

### Phạm vi / lát sau

- Không đụng DB thật, `accounts.txt`, binary server clone; không sửa script/engine/overlay/`Station.txt`/MapList; không nạp script NPC/trap riêng trong Biện Kinh. Phần còn lại ngoài T2-4: world 100 (朱仙镇) vẫn 0 cells và không hiện trên menu nào. Commit **local-only, chưa push**.

### Gate (T2-4b)

`~/harness/gates/verify.sh .` PASS (bước riêng, trước commit, exit 0); chạy thêm `cargo test -q --workspace` trực tiếp (exit 0): mọi nhóm `ok`, 0 failed (client 96, gameserver 152, giao thức 15, 7, 2, 1, 14, 10).

## M-obj2 — kiểm kê mọi Kind obj thật trong `Region_S` đã nạp; chỉ Box/Prop có instance; mô hình hoá trạng thái mở/đóng của Box theo C++

### 1. Kiểm kê dữ liệu thật (chỉ đọc; python đọc `Region_S` section 3 + `ObjData.txt` theo đúng layout `KSPObj` 24 byte của M-obj)

- Phạm vi: 56 slot `.wor` Loaded trong `WorldSet.ini` hiện tại (60 slot listed, thiếu `.wor` 63/64/88/89; world 100 không có thư mục region nên `load_all` không phục vụ, không có obj). Quét toàn bộ 20.664 file `*_Region_S.dat` của server (cả 280 bản ghi đều nằm trong 56 slot đã nạp; không có obj nào khác trong map chưa nạp) ra **280 instance**, 29 world có obj.
- Bảng `ObjData.txt` có 333 template: `Body` 227, `Item` 42, `Prop` 28, `Box` 15, `RandSound` 10, `LoopSound` 6, `Money` 5. **Không có template nào** kind `Door`/`Trap`/`MapObj`/`Light`.

| Kind | Instance trong map đã nạp | Có script path | Template thật dùng | Distinct script | Script có trong repo (distinct) | Script thiếu (distinct) | Trạng thái |
|---|---:|---:|---|---:|---:|---:|---|
| Box | 128 | 128 | 2,3,4,5,6,7,8,39,294–297,300 | 100 | 56 | 44 | đã cài (M-obj/M-obj-fix) + trạng thái mở/đóng M-obj2 |
| Prop | 152 | 151 (1 instance template 283 `亮银矿` world 78 (43598,102469) không script) | 1,272,279,281,283–285,288,291,293,301–303 | 70 | 35 | 35 | đã cài (M-obj); SetPropState ẩn/hiện giữ nguyên |
| Body | 0 | 0 | — | 0 | 0 | 0 | backlog: 0 instance; client-only theo C++ |
| Item | 0 | 0 | — | 0 | 0 | 0 | backlog: 0 instance; not script-click theo C++ |
| Money | 0 | 0 | — | 0 | 0 | 0 | backlog: 0 instance; not script-click theo C++ |
| RandSound | 0 | 0 | — | 0 | 0 | 0 | backlog: 0 instance; client-only theo C++ |
| LoopSound | 0 | 0 | — | 0 | 0 | 0 | backlog: 0 instance; client-only theo C++ |
| Door | 0 | 0 | không có template | 0 | 0 | 0 | backlog: 0 template/0 instance; C++ click không chạy script |
| Trap | 0 | 0 | không có template | 0 | 0 | 0 | backlog: 0 template/0 instance; trap obj là skill-trap theo tick, không phải click script |
| MapObj / Light | 0 | 0 | không có template | 0 | 0 | 0 | backlog: 0 template/0 instance; client-only theo C++ |

- Nhóm thư mục script (theo instance có script path / distinct script): Box 128 instance = `obj/Obj` 97 (76 distinct) + `地图Obj` 21 (20 distinct) + `trap` 3 (3 distinct: 2 portal `洞庭湖底…` + `井底迷宫to武当派.lua`) + `missions/citywar_global` 7 (1 distinct `citybulletin.lua`, thiếu trong repo); Prop 151 instance = `obj/Obj` 127 (54 distinct) + `地图Obj` 24 (16 distinct). Cả hai kind đều dùng đường dẫn GBK trong record, `ObjData.ScriptName` rỗng như M-obj đã chốt.
- 280/280 bản ghi có `nState = 0` (Box CLOSE, Prop DISPLAY) theo đúng `KSPObj`; không có instance nào ở trạng thái mở/ẩn ban đầu.
- Kết luận phạm vi: chỉ **Box** và **Prop** vừa có instance thật vừa có script trong repo → chỉ cài/hỗ trợ tương tác script cho hai kind này; các kind còn lại **không** mở rộng `interactive()` lần này (giữ `fail not_interactive`), ghi backlog kèm số liệu trên.

### 2. Ngữ nghĩa C++ gốc chốt cho từng kind

- **CheckClientKind** (`original-jxonline-minhphung/server/LINUX/Core/KObjSet.cpp:844-865`): trả `1` (client-only) cho `MapObj, Body, LoopSound, RandSound, Light`; trả `0` (server load) cho `Door, Trap, Prop, Box, Item, Money`; default `-1`. `ServerLoadRegionObj` (`KObjSet.cpp:574-639`, `641-700`) bỏ qua `CheckClientKind != 0` ⇒ server gốc không hề tạo obj client-only; với obj server nó đọc `KSPObj`, `SetState(sData.nState)`, gắn script instance. `ClientLoadRegionObj` (`KObjSet.cpp:492-538`) không dùng `sData.szScript` cho kind client-only.
- **ObjMouseClick server** (`KProtocolProcess.cpp:3605-3673`): chỉ có nhánh `Obj_Kind_Box` (khi `m_nState == OBJ_BOX_STATE_CLOSE`) và `Obj_Kind_Prop` (khi `m_nState == OBJ_PROP_STATE_DISPLAY`) gọi `Object[nObjIdx].ExecScript(nIndex)`, với khoảng cách `<= defMAX_EXEC_OBJ_SCRIPT_DISTANCE = 200` (`GameDataDef.h:28`). `Obj_Kind_Door` là `break` (không script); `Item/Money/Trap/Body/Light/…` không vào switch này.
- **Box** (`KObj.h:35-36` `OBJ_BOX_STATE_CLOSE=0`, `OBJ_BOX_STATE_OPEN=1`; `KObj.cpp:308-329` `SetState` gọi `BoxClose/BoxOpen`; `KObj.cpp:348-371` `BoxOpen` đặt `m_nBornTime = m_nLifeTime`, `BoxClose` đặt `m_nBornTime = 0`; `KObj.cpp:595-607` server `Activate` giảm `m_nBornTime` mỗi tick, `<=0` thì `SetState(CLOSE)`). `SetPropState([state])` (`ScriptFuns.cpp:3626-3643`) chuẩn hoá tham số `0`→0, khác 0→1 rồi `Object[nIndex].SetState(nState)` ⇒ trên Box: state 1 = **mở** (mở trong `LifeTime` frame rồi tự đóng), state 0 = **đóng**; trên Prop: state 1 = ẩn (`BornTime=LifeTime`, hết giờ hiện lại), state 0 = hiện.
- **Prop**: `KObj.cpp:700-707` server tick giảm `BornTime` khi `OBJ_PROP_STATE_HIDE`, `<=0` thì `SetState(OBJ_PROP_STATE_DISPLAY)`; đã mô hình ở M-obj bằng `hidden_until` (`LifeTime` frame).
- **Item/Money** (backlog, bằng chứng): không phải script click; client `KPlayer::CheckObject` gọi `PickUpObj` (`KPlayer.cpp:5997-6000`), gửi `c2s_playerpickupitem` (`KPlayer.cpp:2903-2939`) → `KProtocolProcess::PlayerPickUpItem` (`KProtocolProcess.cpp:3429-3434`) → `KPlayer::ServerPickUpItem` (`KPlayer.cpp:3625-…`) cộng vào `m_ItemList`/money theo `m_nItemDataID`/`m_nMoneyNum` (đường rơi/nhặt hiện có của repo là `GroundItem`/`pickup`, không chung state với obj script). Không có instance Item/Money trong `Region_S` nào → không nối.
- **Door** (backlog): `CheckClientKind=0`, `ObjMouseClick` case Door `break` (`KProtocolProcess.cpp:3660-3661`), chỉ đổi state qua `SetState`/`DoorOpen/DoorClose` (`KObj.cpp:321-326`, `374-396`) và client hiển thị frame; server không chạy script khi bấm; 0 template/0 instance trong dữ liệu.
- **Trap obj vs trap đất section 1** (backlog): `Obj_Kind_Trap` là trap kỹ năng trong `KObj::Activate` (state STOP/ACTIVE/ACTING, `FindEnemy`/`CastSkill`/`TrapAct`, `KObj.cpp:715-1015`, phần skill bị comment “not end” trong bản gốc) — trigger theo tick/kỹ năng, không phải click script. Khác hoàn toàn trap đất section 1 của `Region_S` (mảng ô `uTrapId` 8 byte/entry mà `region.rs::collect_traps_in_region` đọc và lệnh `move` chạy script trap, ví dụ `唐门to成都.lua`). Không có template/instance Trap obj trong dữ liệu.
- **Body / MapObj / LoopSound / RandSound / Light**: `CheckClientKind=1` (client-only, `KObjSet.cpp:844-865`), server không load (`ServerLoadRegionObj` bỏ qua); `Body` là xác NPC do client animate/`LifeTime` giảm (`KObj.cpp:587-592`), `MapObj/Light` vẽ/animate client (`KObj.cpp:563-586`), `LoopSound/RandSound` phát âm thanh client (`KObj.cpp:577-584`). Không cài phía server; không có instance nào trong `Region_S`.

### 3. Cài đặt phía server (diff nhỏ)

- `bins/gameserver/src/objects.rs`: thêm `ObjInstance.box_open_until: AtomicU64` (0 = đóng) + `box_is_open_at(now)`, `open_box_from(now)` (`now + life_time.max(1)`), `close_box()`. `build_objs` khởi tạo 0 (tất cả Box thật đang CLOSE, `LifeTime=0` với mọi template Box 2,3,4,5,6,7,8,39,294–297,300). Không đổi `interactive()`/`visible_at`/`hide_from`/`show`.
- `bins/gameserver/src/listen.rs` lệnh `obj`: giữ nguyên thứ tự fail `not_interactive`/`no_obj`/`too_far`; Box đang mở thì C++ không ExecScript nên trả `ok obj\n` không chạy script (vẫn kiểm khoảng cách/world). Sau khi script commit, `SetPropState` áp đúng kind: Prop ẩn/hiện như cũ; Box `Some(true)` → `open_box_from(now)` (mở trong `LifeTime` frame rồi tự đóng theo `now >= box_open_until`), `Some(false)` → `close_box()`. `ObjKind::Other` không bị ảnh hưởng (`fail not_interactive` trước khi tới script).
- `bins/gameserver/src/lua_vm.rs`: chỉ sửa doc comment `ScriptOutcome.prop_hidden` cho đúng nghĩa Prop/Box.
- **Persist**: trạng thái obj chỉ nằm trong `World.objs` (giống `hidden_until` của Prop), không ghi SQLite; restart server dựng lại `build_objs` từ `Region_S` (state 0) nên Box đóng/Prop hiện lại — đúng mô hình C++ gốc (obj runtime dựng từ `ServerLoadRegionObj`, không lưu DB).
- **Client**: không sửa. Không có kind mới nào xuất hiện; Box/Prop vẫn qua dòng `obj …` + `mapobj.rs` hiện tại. (Khi Box mở, server chặn click script nhưng client vẫn vẽ frame 0; dữ liệu thật chưa có Box script nào gọi `SetPropState` nên không cần sync frame/trạng thái mở ở lát này.)

### 4. Test

- `bins/gameserver/src/objects.rs::tests::box_open_uses_life_time_and_closes_explicitly` (mới): mở ở frame 100, `LifeTime=2400` ⇒ mở tại 100/2499, đóng tại 2500; `close_box()` đóng ngay.
- `bins/gameserver/src/listen.rs` (dữ liệu thật, `boot` → `load_map` → `build_objs`):
  - `real_box_obj_opens_with_set_prop_state_and_skips_click_while_open` (mới): tìm Box thật template 2 (`宝箱2`) world 81 script `wdobj01.lua` (instance thật); gán tạm script thật `两湖区\巴陵县\obj\玉佩.lua` (vì **không có** script Box nào trong dữ liệu gọi `SetPropState`; ghi rõ fixture) → frame 10 click mở (nhận `紫烟玉佩=1`, `hidden_until=0`, `box_is_open_at(10)`), click lại cùng frame trả `ok obj` không nhận thêm, frame 11 (`LifeTime=0` ⇒ đóng) click chạy lại script nhận `紫烟玉佩=2`.
  - `box_obj_closes_when_set_prop_state_zero_runs_on_it` (mới): Box thật world 81 + script fixture tạm `SetPropState(1); SetPropState(0)` (không có script thật nào gọi `SetPropState(0)`) → sau click đóng ngay, click lại cùng frame vẫn chạy script (chứng minh nhánh đóng).
  - `unsupported_obj_kinds_still_fail_not_interactive` (mới): fixture `ObjKind::Other` với script thật (không có instance kind khác trong dữ liệu) → `fail not_interactive`, giữ fail reason.
  - Hồi quy nguyên văn: `baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time` (Prop thật 303 玉佩, ẩn 2400 frame rồi hiện), `box_obj_with_set_prop_state_script_stays_visible` (Box tổng hợp + script 玉佩: vẫn hiện, `hidden_until=0`, bấm lại `ok obj`), `baling_task_47_runs_through_the_jade_obj_over_protocol`, `real_tangmen_portal_objs_return_to_the_saved_point_once_over_protocol` (Box thật template 39 portal 1/2), `tangmen_map_objs_load_from_real_data_including_the_two_portal_instances`, `obj_command_is_ignored_without_login_or_enter_and_rejects_bad_ids`.
- Không có test client mới (không đổi client). Toàn bộ nhóm `obj` gameserver xanh; `cargo test -q --workspace` và gate chạy trước commit (kết quả ở báo cáo worker / cuối lát).

### 5. Giới hạn / backlog

- Không kind nào ngoài Box/Prop có instance thật trong 56 world đã nạp ⇒ không cài Item/Money/Door/Trap/Body/MapObj/LoopSound/RandSound/Light phía server; không sửa dữ liệu `Region_S`/`ObjData.txt`/script gốc.
- Script Box/Prop thật còn thiếu trong repo: Box 44 script distinct (52 instance), Prop 35 script distinct (89 instance + 1 instance không script) vẫn trả `fail lua` như cũ. Đây là việc port script, không phải hạ tầng obj.
- Box mở/đóng chỉ ở server logic (không có frame sync mở/đóng ở client); chưa mô hình hoá `ObjData.Height`/sprite frame chính xác.
- Trạng thái runtime không persist qua restart (theo gốc). Commit local-only, chưa push.

## M-obj3 — port nốt 79 script Box/Prop còn thiếu để lệnh `obj <id>` không còn `fail lua`

### 1. Kiểm kê lại trước khi port (python đọc `Region_S` section 3 + `ObjData.txt` theo layout `KSPObj` 24 byte, 60 slot `WorldSet.ini` / 56 slot có `.wor`, đúng 280 instance thật)

Tự đếm lại khớp số M-obj2: **280** instance Box/Prop (Box 128, Prop 152), trong đó 279 instance có script path và 1 instance Prop template 283 `亮银矿` world 78 `(43598,102469)` không có script path (giữ nguyên, không port được vì không có đường dẫn trong dữ liệu). Script path bắt đầu bằng `\script\...`; so khớp với `data/server` theo `\`/`/` và khác hoa/thường như `DataRoot`.

| Kind | Nhóm thư mục | Distinct thiếu trước | Instance thiếu trước | Đã port | Còn thiếu sau |
|---|---|---:|---:|---:|---:|
| Box | `obj/Obj` | 26 | 28 | 26 | 0 |
| Box | `地图Obj` | 17 | 17 | 17 | 0 |
| Box | `trap` | 0 | 0 | 0 | 0 |
| Box | `missions/citywar_global` (`citybulletin.lua`) | 1 | 7 | 1 | 0 |
| **Box tổng** | | **44** | **52** | **44** | **0** |
| Prop | `obj/Obj` | 24 | 72 | 24 | 0 |
| Prop | `地图Obj` | 11 | 17 | 11 | 0 |
| Prop | `trap` | 0 | 0 | 0 | 0 |
| **Prop tổng** | | **35** | **89** | **35** | **0** |
| **Tổng** | | **79** | **141** | **79** | **0** |

- Nhóm `trap` có 3 script distinct (2 portal `洞庭湖底…` + `井底迷宫to武当派.lua`) nhưng trước lát đã có đủ trong repo, không nằm trong tập thiếu. Nhóm `missions/citywar_global` chỉ có `citybulletin.lua` (7 instance Box ở world 1/11/37).
- Tổng file port: **80** = 79 script obj + 1 file Include phụ `data/server/script/Global/TimerHead.lua`. Không có script nào phải bỏ dở; **0** script obj còn thiếu sau lát. File Lua repo tăng 877 → **957** (kiểm `find data/server/script -name '*.lua' | wc -l` = 957; `git ls-files` sau khi add = 957).
- Không đụng `Region_S`/`ObjData.txt`/settings, không nạp map mới, không sửa code engine (lát M-obj3; riêng `cb_set_rev_pos` được sửa ở M-obj3-fix, chỉ thêm test vào `bins/gameserver/src/lua_vm.rs` và `bins/gameserver/src/listen.rs`).

### 2. Cách port và giải mã (80 file UTF-8 + BOM, giữ CRLF, không có LF trần)

Nguồn chỉ đọc `server clone/server1/script/<cùng đường dẫn tương đối>`; mọi 79 script đều tìm thấy ở server1. Giải mã theo từng đoạn lexical, không theo file:
- **Comment**: nếu toàn bộ byte > 0x7F giải mã strict `gb18030` thành công → GBK→Unicode chữ Hán nguyên văn (ví dụ `--中原北区 汴京府 广场牌坊储物箱1`); nếu strict GB18030 lỗi → TCVN3→tiếng Việt bằng đúng bảng `TCVN3_TABLE` đã duyệt (áp dụng cho comment của `TimerHead.lua`).
- **Chuỗi literal Lua** (`"..."`/`'...'`): TCVN3→tiếng Việt bằng bảng đã duyệt; toàn bộ byte cao trong 80 file đều nằm trong bảng T3 (kiểm 0 byte lạ), không có chuỗi Hán ngoài comment.
- Kiểm sau khi ghi: cả 80 file bắt đầu `EF BB BF`, phần sau BOM decode UTF-8 hợp lệ, chỉ có `\r\n` (0 LF trần).

### 3. Include và các điểm phải cắt/adapt (ghi rõ lý do; không có Include treo)

- **Include phụ đã port**: `\script\Global\TimerHead.lua` (nguồn server1 cùng đường dẫn, 1087 byte TCVN3→UTF-8 BOM CRLF) vì `捡拾_cyl20_大曼陀罗花.lua` gọi `Include("\\Script\\Global\\TimerHead.lua")` rồi dùng `CTime`/`FramePerSec` (`SetTimer(3 * CTime * FramePerSec, 8)`). File này chỉ dùng `GetRestTime`/`floor` đã có trong engine/prelude. Không còn Include con nào khác trong 79 script (quét `Include` = 1).
- **`ShowLadder(...)` — cắt 10 file** (`汴京-告示牌2`, `稻香村_告示牌1`, `凤翔府-告示牌2/4`, `唐门-告示牌5`, `峨嵋派-告示牌1`, `成都府-告示牌2/3/4/5`): engine không có callback `ShowLadder`, client cũng không có protocol `s2c_ladderlist`; giữ dòng gọi gốc trong comment `-- M-obj3...` để tham chiếu, `main` còn rỗng nên bấm trả `ok obj` (không `fail lua`), chưa có bảng xếp hạng hiển thị.
- **`AddNote(...)` — cắt 5 call site / 3 file** (`地图_sll50_石头1.lua`, `tmobj01.lua` 3 chỗ, `emobj01.lua`): engine không có UI note (`UI_NOTEINFO`). Phần lõi giữ nguyên: `石头1`/`emobj01` vẫn `Msg2Player` đúng câu, `tmobj01` vẫn `Talk` + `DelItem` + `SetTask`; dòng gốc để trong comment.
- **`GetTimerId()` — adapt 1 file** (`捡拾_cyl20_大曼陀罗花.lua`): engine chưa đăng ký `GetTimerId`; thay bằng `i = 0; if GetRestTime() > 0 then i = 8 end` (script này chỉ đặt timer id 8; nhánh chặn khi có timer khác id 8 không phân biệt được nếu sau này có timer khác). **Đã bị thay bằng callback `GetTimerId` thật ở M-obj3-fix** (xem dưới).
- **`date("%Y%m%d")` — adapt 1 file** (`成都府-告示牌1.lua`): runtime Lua 5.4 không có global `date` kiểu Lua 5.0; đổi sang `os.date("%Y%m%d")` (cùng ngữ nghĩa chuỗi ngày giờ local).
- **City-war API — adapt 1 file** (`missions/citywar_global/citybulletin.lua`): engine chưa có `GetCityArea`/`GetCitySummary`/`NW_GetSealInfo`/`GetCityOwner`/`OpenCityManageUI`. Trong `main` đổi dòng đầu thành `if GetCityArea then nCityID = GetCityArea() else nCityID = 0 end;` để vào nhánh `else` có sẵn của script (`Say("Khu vực không có quản lý. ", 0)`); giữ nguyên các hàm `SayCityStatus`/`ManageCity` (không được gọi khi `nCityID=0`). Chức năng quản lý thành chiến chưa hoạt động, chỉ đảm bảo bấm obj không `fail lua`.
- **Tên phái** — adapt 16 file: server1 dùng tên pinyin (`shaolin`, `tianren`, `tangmen`, `emei`, `cuiyan`, `wudu`, `kunlun`, `gaibang`) trong `GetFaction() == "..."`; repo lưu tên Hán trong `门派设定.ini` và NPC/script hiện hành. Đổi thành `少林派/天忍教/唐门/峨嵋派/翠烟门/五毒教/昆仑派/丐帮` tương ứng để nhánh `SetRevPos` sau `OpenBox` chạy đúng, khớp `BALING_FACTION_CASES`.
- **`SetRevPos(<idx>)` 1 tham số — adapt 31 file** (các script `储物箱`): đổi thành `SetRevPos(<world>, <idx>)` với world lấy từ instance thật của script đó trong `Region_S` (ví dụ 汴京 37/23, 成都 11/5, 唐门 25/15, 凤翔…). Lý do: C++ gốc `LuaSetPlayerRevivalPos` (`ScriptFuns.cpp:2120-2151`) hiểu 1 tham số là `(subworld=-1, revid=idx)` (world hiện tại), còn `cb_set_rev_pos` repo lúc M-obj3 đọc arg1 là world, arg2 là idx ⇒ `SetRevPos(23)` sẽ ghi `(23,0)`. Lỗi engine thật đã gặp ở M-obj3 nên chỉ dữ liệu port mới truyền đủ world để không làm hỏng `rev_pos`. Từ M-obj3-fix, `cb_set_rev_pos` đã được sửa gốc để hiểu dạng 1 tham số (world hiện tại + idx); 31 script đã thích ứng dạng 2 tham số vẫn đúng và các script `储物箱` cũ gọi 1 tham số giờ cũng đúng.
- `SetPropState()` không tham số (2 file `emobj01.lua`, `捡拾_cyl20_大曼陀罗花.lua`) giữ nguyên nghĩa ẩn Prop sau khi nhặt (đã có M-obj2).

### 4. Test chứng minh

- `lua_vm::tests::obj3_ported_scripts_load_and_run_main` (mới): liệt kê đủ 79 đường dẫn script obj; mỗi file phải có BOM UTF-8, decode UTF-8 hợp lệ và chạy `run_script(..., "main")` với nhân vật mặc định trả `Ok` (không lỗi cú pháp/mã hóa/API trên nhánh mặc định). Kiểm thêm `\script\Global\TimerHead.lua` có BOM/UTF-8.
- `listen::tests::obj3_ported_sign_storage_and_citywar_scripts_run_over_protocol` (mới, map thật 11+37): Box bia `汴京-石碑1` → `dlg_text Thiết Tháp` + `ok obj`; Box `汴京-告示牌2` (ShowLadder đã cắt) → `ok obj` không `fail lua`; Prop rương `西南北区-成都府-储物箱1` → `msg Tính năng rương chứa đồ chưa mở.` + `ok obj` + `rev_pos == (11,5)` (**cập nhật M-chest1:** kỳ vọng stub đã thay bằng rương mở thật `box 0\nbox_end\n` + `active_box=true` + `rev_pos == (11,5)`, xem mục M-chest1 cuối file); Box `成都府-告示牌1` (dùng `os.date`) → menu `Bảng niêm yết`/`Không màng` + `choose 0` chạy callback `W11_get` → task 11 = 1; Box citywar `citybulletin.lua` → `dlg_text Khu vực không có quản lý. ` + `ok obj`.
- `listen::tests::obj3_ported_mineral_and_flower_scripts_grant_items_hide_props_and_arm_timer` (mới, map thật 11+154): Prop `emobj01` (template 283, task 1 trong khoảng 10*256..20*256 nhánh AddNote đã cắt) → nhận event item `"118"`, `msg Nhặt được một miếng Lượng Ngân Khoáng. `, Prop bị ẩn (`hidden_until > 0`), bấm lại `fail no_obj`; Prop hoa `捡拾_cyl20_大曼陀罗花` (series 2, faction `翠烟门`, task 6 = `20*256+10`, có `Include TimerHead.lua`) → nhận event item `"1"`, `SetTask(6, 20*256+20)`, timer id 8 interval `3*600*18=32400`, 2 message đúng script, Prop bị ẩn. Đây là test chứng minh `TimerHead.lua` được nạp thật (nếu thiếu `CTime`/`FramePerSec` biểu thức `SetTimer` sẽ lỗi).
- `listen::tests::obj3_ported_tangmen_stele_task_and_chest_scripts_run_over_protocol` (mới, map thật 25): Box `tmobj01` (task 2=`20*256+20`, có đủ item 37–40) → `dlg_text Cho dù ngươi...`, `DelItem` đủ 4 item, `SetTask(2, 20*256+40)` lưu DB, không lỗi ở nhánh AddNote đã cắt; Prop `西南北区-唐门-储物箱1` với faction `唐门` → `msg OpenBox` + `rev_pos == (25,15)` (**cập nhật M-chest1:** hiện kỳ vọng `box 0\nbox_end\n` + `active_box=true` + `rev_pos == (25,15)`, xem mục M-chest1 cuối file).
- Sửa test cũ `listen::tests::tangmen_map_objs_load_from_real_data_including_the_two_portal_instances`: `西南北区-唐门-储物箱1.lua` giờ có trong repo nên kỳ vọng `fail lua` đổi thành `msg Tính năng rương chứa đồ chưa mở.` + `ok obj`, state không đổi (**cập nhật M-chest1:** kỳ vọng hiện tại là rương mở thật `box 0\nbox_end\n` + `active_box=true`, `state_sig` vẫn không đổi vì `active_box` là trạng thái phiên; xem mục M-chest1 cuối file).
- Kết quả: 4 test mới `obj3...` pass; `cargo test -q --workspace` pass (96 + 160 + 15 + 7 + 2 + 1 + 14 + 10 test, 0 fail).

### 5. Còn lại / giới hạn

- **0 script Box/Prop có instance thật còn thiếu trong repo.** Còn 1 instance Prop template 283 `亮银矿` world 78 không có script path trong `Region_S` (không phải script thiếu trong repo; vẫn `fail not_interactive` như M-obj2).
- Chức năng chưa đầy đủ do API engine chưa có (không sửa engine): bảng xếp hạng `ShowLadder` (10 sign, chỉ `ok obj`), ghi chú `AddNote` (3 file), quản lý thành chiến `citybulletin` (chỉ nhánh không có quản lý), `GetTimerId` xấp xỉ bằng timer hiện có.
- Lỗi engine `cb_set_rev_pos` 1 tham số đã được sửa ở M-obj3-fix; các script port mới truyền `(world, idx)`, các script `储物箱` cũ gọi 1 tham số giờ cũng đúng.
- Không sửa `HANDOFF.md`: đọc toàn bộ không có câu nào nói “script obj còn thiếu” (chỉ có mô tả portal obj đã kích hoạt); theo yêu cầu chỉ sửa câu như vậy nếu có. Số script Lua hiện tại 957 ghi ở đây và ở trên.
- Commit local-only, chưa push.

## M-obj3-fix — sửa `cb_set_rev_pos` để `SetRevPos(idx)` dùng world hiện tại

### Căn cứ C++

- Đăng ký Lua: `SetRevPos` → `LuaSetPlayerRevivalPos` tại `original-jxonline-minhphung/shared/Core/Src/ScriptFuns.cpp:5040`.
- `LuaSetPlayerRevivalPos` (`ScriptFuns.cpp:2120-2151`) đọc `nParamCount = Lua_GetTopIndex(L)`: `>= 2` lấy `arg1 = subworld`, `arg2 = revid`; `== 1` đặt `nSubWorldId = -1`, `nRevId = arg1`; `== 0` `return 0` không đổi. Không còn điều kiện biên nào khác.
- `KPlayer::SetRevivalPos` (`original-jxonline-minhphung/shared/Core/Src/KPlayer.cpp:982-1001`): nếu `nSubWorld >= 0` dùng đúng `nSubWorld`; nếu `< 0` (dòng 984-990) dùng `SubWorld[Npc[m_nIndex].m_SubWorldIndex].m_SubWorldID` = world hiện tại của nhân vật; sau đó `GetRevivalPosFromId(world, nReviveId)` tra tọa độ (dòng 995). Khai báo: `KPlayer.h:349`.

### Sửa engine

- `bins/gameserver/src/lua_vm.rs:1116` `cb_set_rev_pos`: dùng `(lib.gettop)(l)`; `0` đối số trả 0 không đổi `rev_pos`; `1` đối số phải là number chuyển được sang integer (`lua_type == LUA_TNUMBER`, `tointegerx` ok) ⇒ `rev_pos = (ctx.player.world, idx)`; non-number ⇒ trả 0 không đổi; `>= 2` đối số giữ cách cũ `(arg1, arg2)` (C++ cũng chỉ đọc 2 đối số đầu). Mutation vẫn nằm trong `ScriptPlayerView.stats`; `listen.rs::state_sig` có `rev_world`/`rev_index` nên `commit_change` ghi DB như các mutation stats khác.
- 31 script đã thích ứng `SetRevPos(world, idx)` ở M-obj3 giữ nguyên, vẫn đúng khi `top >= 2`.

### Test chứng minh

- `lua_vm::tests::set_rev_pos_one_arg_uses_current_world_and_two_args_keep_world_idx`: script thật `襄阳-储物箱1.lua` (`SetRevPos(29)`) ở world 53 ⇒ `(53,29)`; script inline world 53 ⇒ `(53,29)`, world 25 ⇒ `(25,29)`; `SetRevPos(25,15)` ⇒ `(25,15)`; `SetRevPos()`, `SetRevPos('29')`, `SetRevPos(nil)`, `SetRevPos({})` không đổi `rev_pos`; 3 đối số lấy 2 đầu như C++.
- `lua_vm::tests::one_arg_set_rev_pos_respawns_at_real_revive_point_after_death`: script thật `巴陵县-储物箱1.lua` (`SetRevPos(19)`) ở world 53 ⇒ `rev_pos=(53,19)`; nhân vật vào map luyện tổng hợp 9001, bị NPC giết qua `combat::tick_npcs` với `RevivePos.ini` thật ⇒ `pending_warp == Some((53, 52032, 101696))`, về world 53 `(52032,101696)` (đúng `[53] 19=52032,101696`), `fight_state=0`, đầy sinh lực, `save_pending=true`.
- Hồi quy chạy riêng: `cargo test -q --bin gameserver revive` (9 test: 2 test mới + M3.1 `death_warps_*`/`death_falls_back_*`/`parse_revive_points_*`/`real_revive_pos_ini_matches_known_points`/`real_revive_points_of_loaded_worlds_are_walkable`), `obj3` (4 test), `task_47` (1 test) đều PASS. Gate `~/harness/gates/verify.sh .` PASS (`[gate] cargo PASS`).
- Commit local-only, chưa push.

### M-obj3-fix (tiếp) — sửa BLOCK `GetTimerId` và port `RevivePos.ini`

- **BLOCK**: `data/server/script/西南南区/翠烟门/翠烟门/obj/捡拾_cyl20_大曼陀罗花.lua` bản M-obj3 thích ứng `i = 0; if GetRestTime() > 0 then i = 8 end` làm sai ngữ nghĩa quan sát được: gốc dùng `i = GetTimerId()` rồi chặn khi `i ~= 0 and i ~= 8` (`Talk` + `return`). Repo có timer id 1 thật đang hoạt động (`巴陵县_酒店老板对话.lua` `SetTimer(14400, 1)` nhiệm vụ rượu), nên người đang mang timer 1 bấm hoa: bản gốc chặn (`i=1`), bản port đi tiếp trao item và ẩn Prop.
- **Sửa đúng**: thêm callback `GetTimerId` trong `bins/gameserver/src/lua_vm.rs` (`cb_get_timer_id`, đăng ký cạnh `SetTimer`/`StopTimer`/`GetRestTime`) trả `ctx.player.stats.timer.map_or(0, |t| t.id)` dạng số nguyên (`pushinteger`); không đổi hành vi `SetTimer`/`StopTimer`/`GetRestTime`. Khôi phục đúng 1 dòng trong script hoa về `i = GetTimerId()` (giữ nguyên phần port khác, UTF-8 BOM + CRLF); lệch tính năm cũ dùng `GetRestTime` thay thế đã bị gỡ bỏ hoàn toàn.
- **Test**: `lua_vm::tests::get_timer_id_reports_role_timer_id_and_zero_without_or_after_stop` (không timer → 0, `SetTimer(...,1)` → 1, id 8 → 8, `StopTimer` → 0, ghép chuỗi số nguyên); `lua_vm::tests::flower_obj_uses_real_timer_id_to_block_grant_and_hide` (timer id 1 qua `SetTimer` → `Talk` chặn, không nhận item `"1"`, `prop_hidden=None`, task không đổi; không timer → nhận item/ẩn Prop/`SetTask(6,20*256+20)`/timer 8; timer id 8 → nhận item/ẩn Prop nhưng không nâng task, đúng script gốc). Hồi quy timer/obj3 xanh.
- **CHECK dữ liệu `RevivePos.ini`**: port nguyên văn 5 section còn thiếu `[103]` (51=59040,95456; 52=51840,101120), `[115]` (53/54=48032,117504), `[131]` (57=50624,101600; 58=47616,98208), `[154]` (61=12896,43552; 62=9056,41824), `[183]` (70=55872,85536; 71=47712,101664) từ `/Volumes/JXSERVER FULL/ALL JX/server clone/server1/settings/RevivePos.ini`, kèm dòng `region=` từng section, nối cuối file repo bằng CRLF, giữ nguyên từng byte phần trước. 9 script rương 5 phái mới nạp (`SetRevPos(103,51/52)`, `(115,53)`, `(131,57/58)`, `(154,61/62)`, `(183,70/71)`) giờ tra được đủ.
- **Test revive**: `lua_vm::tests::new_faction_kunlun_chest_rev_pos_respawns_at_ported_revive_point` chạy thật `昆仑派储物箱1.lua` (`SetRevPos(131,57)`) với faction `昆仑派` ⇒ `rev_pos=(131,57)`; nhân vật chết ở map luyện 9001 với `RevivePos.ini` thật ⇒ `pending_warp == Some((131, 50624, 101600))`, về `(131,50624,101600)`. Commit local-only, chưa push.

## M-obj3-name — dịch tên obj theo overlay tại dòng `obj` trong reply `npcs`

- **Điểm áp dụng**: `bins/gameserver/src/listen.rs:2475` (nhánh dựng dòng `obj` trong lệnh `npcs`), đổi `o.name.replace(' ', "_")` thành `world.player_tables.vi.translate(&o.name).replace(' ', "_")`. Không đổi format dòng, id/tọa độ/template/kind, không đổi `ObjInstance.name` (tên template gốc trong `ObjData.txt` vẫn giữ nguyên cho script/item và test dữ liệu). Mọi obj kind đi qua nhánh này (nếu có khóa trong `data/vi/overlay.tsv`) đều được dịch.
- **Kiểm kê lại (python đọc `Region_S` section 3 + `ObjData.txt`, 56 world Loaded)**: 280 instance Box/Prop; 279 instance interactive (Box/Prop có script path) → 26 template distinct tên thực sự được gửi qua dòng `obj`. Trong đó 3 template đã có khóa sẵn trong overlay (`281 灵芝` → `Linh Chi`, `293 何首乌` → `Hà Thủ Ô`, `303 紫烟玉佩` → `Tử Yên Ngọc Bội`), **thêm 23 khóa** mới vào `data/vi/overlay.tsv` (dòng 501–523):
  - Box: `2 宝箱2`, `3 告示牌1`, `4 告示牌2`, `5 告示牌3`, `6 路标1`, `7 路标2`, `8 路标3`, `39 传送点` (→ `Điểm truyền tống`), `294 路标41`, `295 路标42`, `296 路标43`, `297 路标44`, `300 路标53`.
  - Prop: `1 宝箱1`, `272 大曼陀罗花`, `279 当归`, `283 亮银矿`, `284 赤铜矿`, `285 磁铁矿`, `288 石头`, `291 朱砂`, `301 牛皮`, `302 树杈`.
  - Template 283 có 1 instance không script (world 78) không đi qua dòng `obj`, còn 9 instance interactive khác vẫn đi qua nên có khóa.
- **Parser client**: không sửa `bins/client/src/mapobj.rs` (parser tách theo khoảng trắng rồi đổi `_` → khoảng trắng; phía server đổi khoảng trắng trong bản dịch thành `_` như cũ nên tên tiếng Việt có dấu/khoảng trắng parse đúng). Chỉ thêm 1 assertion vào test `parses_server_obj_lines` với dòng `obj 9 127376 167568 39 box Điểm_truyền_tống` → `Điểm truyền tống`.
- **Test**: `vi_overlay::tests::real_overlay_and_keys_in_repository_scripts` bổ sung nguồn `data/server/settings/obj/ObjData.txt` vào danh sách kiểm tra khóa overlay (tên template obj hợp lệ). `listen::tests::obj_lines_translate_names_through_overlay_and_keep_unkeyed_names` (mới, world 25 thật): dòng `obj` portal có `Điểm_truyền_tống` (không còn `传送点`), id/tọa độ/template/kind giữ nguyên; obj tên `未翻译名称` không có khóa vẫn giữ nguyên Hán. Cập nhật kỳ vọng 2 dòng trong `baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time` từ `紫烟玉佩` sang `Tử_Yên_Ngọc_Bội` (tên item/event và `ObjInstance.name` vẫn là `紫烟玉佩`). Hồi quy portal/task47/client parse xanh; gate `~/harness/gates/verify.sh .` chạy trước commit.
- **Giới hạn còn lại (lịch sử M-obj3-name)**: các tên template obj chưa có khóa overlay vẫn hiển thị chữ Hán trên client cho tới lượt quét tên sau; không dịch 333 template `ObjData.txt`, chỉ 26 template có instance interactive thật trong map đã nạp. Commit local-only, chưa push. **Cập nhật M-vi-objnames:** đã có bảng riêng `data/vi/obj_names.tsv` (99 tên Hán template 1..333, gồm 26/26 tên interactive) + fallback overlay; dòng `obj` trong `npcs` hiện tra `obj_names.display_with` trước, quét 57 world đã nạp còn 0/26 tên interactive là chữ Hán.

## M-combat2 — kháng hệ của quái và sát thương độc theo thời gian

Thay dòng "LỆCH TẠM" (cộng gộp không kháng) của M2.6a cho phần nguyên tố và `poisondamage_v`. Phạm vi: **chỉ mục tiêu là NPC, chỉ chiêu chủ động có công thức**.

### Ngữ nghĩa gốc đã chốt (trước khi code)

Trích từ `original-jxonline-minhphung/server/LINUX/Core/` (`KNpc.cpp` trùng nội dung với `shared/Core/Src/KNpc.cpp`).

| Điểm | Gốc | Vị trí C++ |
|---|---|---|
| Nguồn kháng | cột `FireResist`/`ColdResist`/`LightResist`/`PoisonResist` của `NpcS.txt` là chuỗi tham số, truyền vào `GetNpcLevelData(level, name, "b\|k")` của `LevelScript` = `floor(k·level + b)`; chuỗi ngắn hơn 3 ký tự hoặc không có script ⇒ 0 | `KNpcTemplate.cpp:275-285`, `306-320`; `script/npclevelscript/standard.lua`, `army.lua` |
| Trần riêng | cột `FireResistMax`/`ColdResistMax`/`LightResistMax`/`PoisonResistMax`, **mặc định 0** (thiếu cột ⇒ kháng dương bị kẹp về 0) | `KNpcTemplate.cpp:111-114` |
| Kẹp | `if (nRes > ResistMax) nRes = ResistMax; if (nRes > MAX_RESIST) nRes = MAX_RESIST;`, `MAX_RESIST = 95`; **không kẹp dưới** (kháng âm tăng damage) | `KNpc.cpp:2206-2214` (lửa; các hệ khác cùng dạng), `GameDataDef.h:128` |
| Áp kháng | `nDamage = nDamage * (100 - nRes) / 100;` chia nguyên, cắt về 0, từng packet riêng | `KNpc.cpp:2314` |
| Thứ tự packet | vật lý, băng, lửa, lôi, độc, magic; mỗi packet một lần `CalcDamage` (roll riêng `nMin + g_Random(nMax-nMin)`) | `KNpc.cpp:2400-2437` |
| Ý nghĩa `poisondamage_v` | `nValue[0]` = damage mỗi lần, `nValue[1]` = thời lượng (frame), `nValue[2]` = chu kỳ (frame, tối thiểu 1) | `KNpc.cpp:2415-2417`, `2567-2575` |
| Lúc trúng | packet độc gây **ngay một lần** `nValue[0]` (min = max, không roll), có kháng độc | `KNpc.cpp:2412` |
| Tick | mỗi frame `nTime--`; nếu `nTime % chu_kỳ == 0` thì `CalcDamage(..., nValue[0], nValue[0], damage_poison, ...)`, tức **mỗi tick lại qua kháng độc của mục tiêu**; damage mỗi tick **không giảm dần** | `KNpc.cpp:783-793` |
| Trúng lại khi còn độc | không thay thế mà trộn: `d = ((c1+c2)·d1/c1 + (c1+c2)·d2/c2)/2`, `t = (t1·d1·c2 + t2·d2·c1)/(d1·c2 + d2·c1)`, `c = (c1+c2)/2`; hết hạn (`nTime == 0`) thì đặt mới | `KNpc.cpp:2413-2434` |
| Người gây độc | `m_nLastPoisonDamageIdx = nAttacker` mỗi packet độc > 0 ⇒ người gây độc gần nhất | `KNpc.cpp:2283` |
| Chết / hồi sinh | chết tắt `m_ProcessState`; hồi sinh gọi `ClearNormalState` (xoá `m_PoisonState`) | `KNpc.cpp:943+`, `1410`, `5670+` |

Trường độc của các chiêu Đường Môn (đọc từ script gốc): 47 `夺魂箭.lua` = `(1+floor(lv/2), 100, 10)`; 50 `双向箭.lua` = `(1+lv, 120, 15)`; 54 `漫天花雨.lua` = `(3+lv, 180, 18)`.

### Triển khai

- `combat.rs`: `NpcTemplate.resist` (4 cột tham số + 4 cột Max từ `NpcS.txt`), `NpcInstance.resist` tính lúc dựng NPC (cả `build_npcs` và `build_dynamic_npc`) qua `NpcLevelScriptEvaluator::eval_resist` gọi đúng `GetNpcLevelData` của script gốc.
- `player.rs::SkillLevelEffect` giữ từng packet (`physics`/`cold`/`fire`/`light`/`poison`) thay cho một cặp `dmg_min/dmg_max` gộp. `poisondamage_v` thành trường damage hợp lệ, nên 4 chiêu chỉ-có-độc trước đây rơi vào công thức tạm `base + lv·8` nay vào bảng công thức: 74, 199, 200, 203.
- `combat.rs::skill_formula_damage`: roll từng packet, packet băng/lửa/lôi áp kháng tương ứng, cộng thêm packet độc lúc trúng. Packet script đầu tiên roll bằng seed cũ (chiêu một packet giữ nguyên số roll), các packet sau dùng seed riêng. Nhánh `physicsenhance_p` không đổi. Chiêu có packet nguyên tố có thể ra 0 damage sau kháng; chiêu khác và đánh thường giữ sàn 1.
- `NpcInstance.poison: Option<PoisonState>` (frame hết hạn, damage/tick, chu kỳ, account + character_id người gây độc). `receive_poison` làm đặt mới/trộn; `tick_npcs` tick độc trước máy trạng thái (quái đang Hurt/Attack vẫn mất máu) theo `(expires_at - now) % chu_kỳ == 0`.
- Kill do độc: `tick_npcs` trả `Vec<PoisonKill>`, `listen.rs::settle_poison_kills` chạy sau khi nhả khoá `accounts`. **EXP**: kill trực tiếp hiện ghi cho account phát lệnh `attack` hạ quái (last hitter, `add_combat_exp`); kill do độc làm tương tự cho **nhân vật gây độc gần nhất** (khớp cả `character_id`), gồm `OnDeath`, thông báo luyện công, `persist` và rơi đồ (dùng chung `spawn_kill_drops`). Người gây độc đã offline ⇒ quái vẫn chết và rơi đồ, không ai nhận EXP.
- Client không sửa: tick và kill do độc đi qua `pending_events` bằng dòng `hit`/`kill` sẵn có, hiện ở reply kế tiếp.

### Test chứng minh

- `combat::tests::element_resist_is_loaded_from_real_npcs_txt_by_level_and_capped` (dữ liệu thật, kind 0; băng/lửa/lôi/độc): 白虎 lv20 = 10/19/0/10; 白虎 lv100 = 50/**90**/0/50 (95 kẹp bởi `FireResistMax=90`); 金钱豹 lv21 = 0/10/10/10; 蜘蛛 lv10 độc = 8; 铜人 lv100 = 95 cả bốn (100 kẹp bởi 95); 练功木桩 (không LevelScript) = 0.
- `combat::tests::resist_formula_matches_calc_damage_integer_math`: 61@19 = 49, 61@95 = 3, 19@95 = 0, kháng âm 61@−15 = 70, 7@−50 = 10, Max 0 ⇒ 0. (Dữ liệu `NpcS.txt` hiện tại không có kháng âm cho quái; ca âm kiểm ở hàm.)
- `combat::tests::each_packet_uses_its_own_resistance`: 10 vật lý + 30@10 + 40@19 + 20@−15 + 7@50 = 10+27+32+23+3 = 95; kháng 0 = 107.
- `combat::tests::receive_poison_sets_then_merges_like_receive_damage`: (4,180,18) trúng lại sau 40 frame ⇒ (8,160,18); (2,t=100,15)+(7,200,5) ⇒ (15,191,10); hết hạn ⇒ đặt mới.
- `combat::tests::poison_ticks_on_remaining_time_multiples_through_hurt_state_and_clears`: (11,100,15), kháng 19 ⇒ 8 máu tại frame +10,+25,…,+100, quái đang Hurt.
- `listen::tests::fire_packet_of_skill_45_is_reduced_by_real_npc_fire_resistance_over_protocol`: 45 lv10, roll `r ∈ [110,318)`, 8 frame: lên 东北虎 lv20 (lửa 0) mất đúng `r` như M2.6a; lên 白虎 lv20 (lửa 19) mất đúng `r·81/100`.
- `listen::tests::poison_of_skill_47_ticks_until_expiry_over_protocol`: 47 lv10; 狐狸 (độc 0) mất 6 tại +10,+20,…,+100 rồi dừng hẳn tới +300; 金钱豹 lv20 (độc 10) mất `6·90/100 = 5` mỗi tick.
- `listen::tests::poison_rehit_merges_damage_and_duration_like_receive_damage_over_protocol`: trúng lại ở +45 (còn 55) ⇒ 12 máu/tick, chu kỳ 10, còn 77: tick tại +7,+17,…,+77.
- `listen::tests::poison_kill_rewards_the_last_poisoner_like_a_direct_kill_over_protocol`: hai người lần lượt gây độc, chết bởi tick ⇒ chỉ người sau nhận 37 EXP, `OnDeath` chạy cho người sau, reply `npcs` của họ có `hit … 0 …` và `kill …`.

Kỳ vọng cũ phải sửa: chỉ ca 47 lv1 trong `script_formula_damage_and_mana_apply_to_learned_active_skills_over_protocol`, từ `roll[19,28)` thành `roll[19,28) + 1`. Lý do không phải kháng (quái mẫu kháng 0) mà là packet độc lúc trúng của 47 lv1 = 1 (`KNpc.cpp:2412`). Kỳ vọng 45 và 46 giữ nguyên.

### Lệch còn lại

- **Kháng của người chơi khi quái đánh chưa làm** (quái vẫn chỉ đánh vật lý `min_dmg..max_dmg`, không chiêu, không độc lên người chơi).
- Packet vật lý (enhance và `physicsdamage_v`) chưa qua `PhysicsResist`, giữ công thức M2.6a-fix2 theo phạm vi lát này.
- Chưa có: đóng băng từ `colddamage_v.nValue[1]`, giáp hệ, mana shield, phản damage, `m_Current*Damage`/`*Enhance` từ trang bị và buff (gồm 55/57), `PoisonTimeReducePercent`.
- EXP gốc chia theo tỉ lệ damage (`m_cDeathCalcExp.AddDamage`); engine này vẫn last-hitter / last-poisoner.
- Ngưỡng chết giữ `hp <= 0` như engine hiện tại (gốc `m_CurrentLife < 0`). Tick độc không tạo aggro, không hút máu/mana. Trạng thái độc chỉ ở runtime, không lưu DB.

Commit local-only, chưa push (`git fetch origin` báo `Repository not found`; rebase-guard trên local refs: `origin/dev` là tổ tiên của HEAD).

## M-combat3 — kháng vật lý của quái và mana của chiêu công thức thiếu `skill_cost_v`

Đóng hai điểm verifier chỉ định sau M-combat2. Phạm vi: mục tiêu là NPC.

### Ngữ nghĩa gốc đã chốt

Trích `original-jxonline-minhphung/server/LINUX/Core/`.

| Điểm | Gốc | Vị trí C++ |
|---|---|---|
| Nguồn kháng | chuỗi cột `PhysicsResist` của `NpcS.txt` truyền vào `GetNpcLevelDataFromScript(pLevelScript, "PhysicsResist", nLevel, szValue1)`, cùng đường với bốn hệ nguyên tố (`standard.lua`: `GetNpcLevelData` không rẽ theo `StyleName`, trả `floor(k·level + b)`) | `KNpcTemplate.cpp:287-288` |
| Trần riêng | cột `PhysicsResistMax`, mặc định 0 | `KNpcTemplate.cpp:115` |
| Kẹp | `nRes = m_CurrentPhysicsResist; if (nRes > m_CurrentPhysicsResistMax) nRes = m_CurrentPhysicsResistMax; if (nRes > MAX_RESIST) nRes = MAX_RESIST;` — giống hệt các hệ nguyên tố, không kẹp dưới, không có nhánh riêng | `KNpc.cpp:2145-2154` |
| Thời điểm áp | roll trước (`nMin + g_Random(nMax - nMin)`, `KNpc.cpp:2135-2141`; với enhance thì biên đã scale từ `AppendSkillEffect` 2493-2497), rồi `nDamage = nDamage * (100 - nRes) / 100` | `KNpc.cpp:2314` |
| Packet nào | packet vật lý là `CalcDamage` đầu tiên của `ReceiveDamage`, giảm riêng rồi mới tới băng, lửa, lôi, độc | `KNpc.cpp:2400-2412` |

### Triển khai

- `combat.rs`: `ResistParams.physics` / `ElementResist.physics`, nạp từ `PhysicsResist` + `PhysicsResistMax`; `lua_vm.rs::eval_resist` gọi với style `PhysicsResist`. 117/455 dòng `NpcS.txt` có chuỗi kháng vật lý (dài ≥ 3); không có dòng nào mang giá trị âm.
- `skill_formula_damage`: roll enhance và roll `physicsdamage_v` đều qua `apply_resist(roll, resist.physics)`. Packet độc không đổi.
- `listen.rs` đánh thường (1/2/53): `apply_resist(base_dmg, npc.resist.physics)`. Như gốc, không có sàn 1 sau kháng; sàn 1 chỉ còn cho effect không có packet damage nào (`has_damage_packet`).
- Mana: chiêu có trong bảng công thức dùng `cost.unwrap_or(0)`; chiêu không có trong bảng giữ 4. Trong dữ liệu hiện tại đúng hai chiêu style 0 có trường damage mà không khai `skill_cost_v`, nên đổi từ 4 về 0: **203** (`poisondamage_v`) và **215** (`lightingdamage_v`). 74/199/200 có `skill_cost_v` thật, không đổi.

### Test

- `combat::tests::physics_resist_is_loaded_from_real_npcs_txt_and_applied_after_the_roll`: 金钱豹 lv20 = 19, lv100 = 90 (95 kẹp bởi Max 90); 东北虎/白虎/狐狸 lv20 = 10; 东北虎 lv200 = 75 (kẹp bởi Max 75); 蜘蛛 lv20 = 0; 练功木桩 = 0. 500 seed: `physicsdamage_v` và enhance ra `r·81/100`; chiêu chỉ-độc không bị kháng vật lý chạm tới.
- `listen::tests::basic_attack_is_reduced_by_real_npc_physics_resistance_over_protocol`: 8 frame, `r ∈ [11,16)`: lên 蜘蛛 lv20 (vật lý 0) mất `r`, lên 金钱豹 lv20 (vật lý 19) mất `r·81/100`.
- `listen::tests::missing_skill_cost_means_zero_mana_only_for_formula_skills_over_protocol`: 203 lv10 đánh được ở mana 0 và ở mana 100, mana giữ nguyên, mất 3 lúc trúng và tick 3 tại +20; 215 trừ 0; 194 (fallback) trừ 4 và `fail no_mana` ở mana 3.

Kỳ vọng cũ đổi theo kháng vật lý:

- `listen::tests::poison_of_skill_47_ticks_until_expiry_over_protocol`: trước `roll + độc`; nay 狐狸 lv20 `roll·90/100 + 6`, 金钱豹 lv20 `roll·81/100 + 5`. Tick độc giữ nguyên 6 và 5.
- `combat::tests::each_packet_uses_its_own_resistance`: thêm vật lý 30 vào ca tổng hợp, `10 + …` thành `7 + …`.

Kỳ vọng cũ đổi vì mana: chỉ helper `allowed` trong `skill_eqt_limit_gates_attack_by_weapon_class_over_protocol` theo quy tắc mới; các số mana ghi tay (12, 16, 20, 0) giữ nguyên. Các test damage trên dummy kháng 0 giữ nguyên số.

### Chưa làm

- **Kháng (kể cả vật lý) của người chơi khi quái đánh** — chưa có mô hình, quái đánh người không đổi.
- EXP chia theo tỉ lệ damage (`m_cDeathCalcExp.AddDamage`); vẫn last-hitter / last-poisoner.
- Chiêu fallback không công thức (`base + lv·8`, ví dụ 46, 194) chưa qua kháng vật lý; ngoài phạm vi lát này.
- Hút máu/mana vẫn tính `max(1)` kể cả khi damage sau kháng bằng 0 (có từ trước; nay đánh thường cũng có thể ra 0).
- Giáp vật lý (`m_PhysicsArmor`) và phản damage chưa có.

Commit local-only, chưa push.

## M-obj4 — kiểm kê lại obj Box/Prop của toàn bộ map đã nạp hiện tại; 0 script thiếu, bổ sung test phủ mọi script obj thật

### 1. Kiểm kê lại trước khi xử lý (python đọc `Region_S` section 3 + `ObjData.txt`, đúng layout `KSPObj` 24 byte và so khớp `\`/`/` + ASCII case-insensitive như `DataRoot`)

- Phạm vi: `WorldSet.ini` có **60 slot**; **56 slot** có `.wor` (thiếu 63/64/88/89); **55 map** có thư mục region để quét (world 100 `中原北区\朱仙镇` thiếu thư mục region như M-obj2), trong đó **29 world** có instance Box/Prop. Không có map nào được nạp thêm sau M-obj3 (mọi commit T2-2a..T2-4b là tổ tiên của M-obj2/M-obj3): tập map và 280 instance y hệt số M-obj2/M-obj3.
- Tổng hiện tại: **280 instance** Box/Prop = Box **128** instance (**100** script distinct) + Prop **152** instance (151 có script path / **70** script distinct; 1 instance template 283 `亮银矿` world 78 `(43598,102469)` không có script path trong `Region_S` như M-obj2).
- So với repo `data/server/script`: cả **279/279 script path** đều tìm thấy file tương ứng (170 script distinct, 100 Box + 70 Prop); **không có script nào thiếu** trước lát này. File Lua repo: **957** (`git -c core.quotepath=false ls-files 'data/server/script/*.lua' | wc -l` = 957; `find data/server/script -name '*.lua' | wc -l` = 957), không thêm/xóa file Lua nào.

| Kind | Nhóm thư mục | Instance | Distinct script | Thiếu distinct trước | Thiếu instance trước | Đã port | Thiếu sau |
|---|---|---:|---:|---:|---:|---:|---:|
| Box | `obj/Obj` | 97 | 76 | 0 | 0 | 0 | 0 |
| Box | `地图Obj` | 21 | 20 | 0 | 0 | 0 | 0 |
| Box | `trap` | 3 | 3 | 0 | 0 | 0 | 0 |
| Box | `missions/citywar_global` (`citybulletin.lua`) | 7 | 1 | 0 | 0 | 0 | 0 |
| **Box tổng** | | **128** | **100** | **0** | **0** | **0** | **0** |
| Prop | `obj/Obj` | 127 | 54 | 0 | 0 | 0 | 0 |
| Prop | `地图Obj` | 24 | 16 | 0 | 0 | 0 | 0 |
| Prop | `trap` | 0 | 0 | 0 | 0 | 0 | 0 |
| **Prop tổng** | | **151** (+1 không script) | **70** | **0** | **0** | **0** | **0** |
| **Tổng** | | **280** | **170** | **0** | **0** | **0** | **0** |

- Chi tiết theo từng world có instance (cột Box/Prop distinct là distinct trong từng world; toàn cục Box 100 do `citybulletin.lua` dùng chung ở 3 world 1/11/37 nên cột distinct theo world cộng lại 102):

| World | Box inst | Box distinct | Box thiếu | Prop inst (có script) | Prop distinct | Prop thiếu | Prop không script |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 20 | 4 | 3 | 0 | 7 | 5 | 0 | 0 |
| 53 | 8 | 8 | 0 | 2 | 2 | 0 | 0 |
| 54 | 8 | 8 | 0 | 2 | 2 | 0 | 0 |
| 55 | 1 | 1 | 0 | 1 | 1 | 0 | 0 |
| 56 | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| 59 | 4 | 4 | 0 | 2 | 2 | 0 | 0 |
| 66 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 67 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 68 | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| 70 | 12 | 5 | 0 | 15 | 3 | 0 | 0 |
| 74 | 12 | 3 | 0 | 0 | 0 | 0 | 0 |
| 78 | 8 | 5 | 0 | 14 | 8 | 0 | 1 |
| 80 | 2 | 2 | 0 | 5 | 5 | 0 | 0 |
| 81 | 6 | 6 | 0 | 2 | 2 | 0 | 0 |
| 82 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 90 | 1 | 1 | 0 | 12 | 5 | 0 | 0 |
| 92 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 101 | 4 | 4 | 0 | 2 | 2 | 0 | 0 |
| 25 | 10 | 8 | 0 | 2 | 2 | 0 | 0 |
| 11 | 12 | 12 | 0 | 12 | 6 | 0 | 0 |
| 13 | 4 | 4 | 0 | 2 | 2 | 0 | 0 |
| 49 | 0 | 0 | 0 | 2 | 2 | 0 | 0 |
| 103 | 0 | 0 | 0 | 35 | 4 | 0 | 0 |
| 183 | 1 | 1 | 0 | 2 | 2 | 0 | 0 |
| 154 | 1 | 1 | 0 | 20 | 3 | 0 | 0 |
| 131 | 2 | 2 | 0 | 2 | 2 | 0 | 0 |
| 115 | 0 | 0 | 0 | 1 | 1 | 0 | 0 |
| 1 | 10 | 7 | 0 | 5 | 5 | 0 | 0 |
| 37 | 10 | 9 | 0 | 4 | 4 | 0 | 0 |
| **Tổng** | **128** | **102 theo world / 100 toàn cục** | **0** | **151** (+1 không script) | **70** | **0** | **1** |

- Nhóm map mới được nêu (13 Nga Mi, 49 Thiên Nhẫn, 103 Thiếu Lâm, 183 Ngũ Độc, 154 Thúy Yên, 131 Côn Lôn, 115 Cái Bang, 109/186/16/161 map con, 1 Phụng Tường, 101 Đạo Hương, 37 Biện Kinh): 109/186/16/161 có 0 instance obj; các map còn lại đều đã có 100% script path trong repo. Không có script mới nào cần port nên không có file/thay thế/cắt API mới ở lát này (các Include/cắt `ShowLadder`/`AddNote`/`citybulletin`/tên phái/`SetRevPos`/`GetTimerId` của M-obj3 giữ nguyên).

### 2. Thay đổi

- Không sửa engine, không sửa `Region_S`/`ObjData.txt`/settings, không nạp map mới, không thêm/xóa script Lua, không có Include phụ mới. Chỉ thêm test hồi quy/phủ dữ liệu thật và cập nhật báo cáo.

### 3. Test chứng minh

- `lua_vm::tests::obj4_loaded_world_obj_scripts_all_exist_and_run_main` (mới): quét thật `world::load_worlds` + `region::load_map` + `ObjTemplateTable::load` trên `data/server`, gom mọi instance Box/Prop → đúng **280 instance**, **170 script distinct**; mỗi file phải mở được từ `DataRoot` (file có BOM thì body UTF-8 hợp lệ) và `run_script(..., "main")` trả `Ok` với nhân vật mặc định (không `fail lua`). Phủ toàn bộ script obj của 29 world, gồm cả các map mới nêu trên.
- `listen::tests::obj4_new_map_box_objs_run_over_protocol` (mới, map thật 101+131): Box `稻香村_告示牌` → `dlg_text Đạo Hương thôn` + `ok obj`; Box `稻香村_告示牌1` (ShowLadder đã cắt) → `ok obj`, không `fail lua`; Box `路标_昆仑派to龙门镇` (world 131) → `dlg_text Đi Long Môn trấn ` + `ok obj`.
- `listen::tests::obj4_new_map_prop_chests_run_over_protocol` (mới, map thật 103+115): Prop `少林派储物箱1` với phái `少林派` → `msg Tính năng rương chứa đồ chưa mở.` + `ok obj` + `rev_pos == (103,51)`; Prop `丐帮储物箱1` (world 115) với phái `丐帮` → cùng thông điệp + `ok obj` + `rev_pos == (115,53)` (**cập nhật M-chest1:** cả hai giờ kỳ vọng rương mở thật `box 0\nbox_end\n` + `active_box=true` thay cho message stub; xem mục M-chest1 cuối file).
- `listen::tests::obj4_map_obj_without_script_still_fails_not_interactive_without_state_change` (mới, map thật 78): instance Prop template 283 `亮银矿` không script path → `obj <id>` trả `fail not_interactive`, `state_sig` trước/sau bằng nhau.
- Hồi quy chạy lại (xanh): `baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time`, `real_tangmen_portal_objs_return_to_the_saved_point_once_over_protocol`, `baling_task_47_runs_through_the_jade_obj_over_protocol`, 4 test `obj3_ported_*`, `obj_command_is_ignored_without_login_or_enter_and_rejects_bad_ids`, `tangmen_map_objs_load_from_real_data_including_the_two_portal_instances`.

### 4. Kết luận / còn lại

- **Thiếu trước = 0, thiếu sau = 0** trên toàn bộ 55 map đã nạp (29 world có obj): không có file nào phải port; `obj <id>` không còn script thiếu trong repo. Còn đúng 1 instance Prop template 283 `亮银矿` world 78 không có script path (vẫn `fail not_interactive` như M-obj2, không phải thiếu file).
- `HANDOFF.md`: đã đọc, không có câu nào nói script obj còn thiếu; không sửa.
- Gate và commit local-only, chưa push (kết quả ở báo cáo worker / cuối lát).

## M-combat3-fix — đưa sát thương fallback `base + lv·8` qua kháng vật lý của quái

Đóng khoảng trống còn lại đã ghi ở mục M-combat3: chiêu không có công thức tiền tính/script (fallback `(base_dmg + skill_lv * 8).max(1)`, ví dụ 46 刀刃机关 SkillStyle 4 bị loại khỏi bảng công thức, và 14/194/227/228 thiếu nhánh `physicsenhance_p`) giờ qua kháng vật lý của NPC mục tiêu.

### Thay đổi

- `bins/gameserver/src/listen.rs:2336`: nhánh fallback gọi `apply_resist((base_dmg + skill_lv * 8).max(1), npc.resist.physics)`. Dùng đúng `apply_resist` (`dmg * (100 - res) / 100`, chia nguyên, không kẹp dưới, kháng đã được kẹp bởi `PhysicsResistMax` rồi 95 lúc dựng NPC), không sàn 1 sau kháng — nhất quán với đánh thường và packet vật lý ở M-combat3. Giữ `.max(1)` trước kháng như công thức cũ.
- Không đổi các đường đã qua kháng: enhance/`physicsdamage_v`/đánh thường (`apply_resist`), nguyên tố, độc.

### Rà soát các đường damage vật lý khác

Đã grep mọi điểm trừ HP quái/người trong `listen.rs` và `combat.rs`:

- `listen.rs` chỉ có một điểm trừ HP quái trong handler attack (`npc.hp = (npc.hp - dmg).max(0)`), dùng chung cho đánh thường / chiêu công thức / fallback (kể cả 46 là bẫy nhưng vẫn đi qua handler attack này; không có đường trap damage riêng).
- `combat.rs::tick_npcs` chỉ trừ HP quái cho tick độc (`apply_resist(poison.damage, npc.resist.poison)` — đã qua kháng độc từ M-combat2).
- `combat.rs` quái đánh người chơi (`role.stats.life`) không phải packet vật lý do người chơi gây ra; kháng phía người chơi chưa có mô hình (backlog như M-combat3).
- Không tìm thấy đường phản damage hay nguồn gây damage vật lý khác vào quái trong hai file này. Không mở rộng thêm.

### Test

- Mới `listen::tests::fallback_skill_damage_is_reduced_by_real_npc_physics_resistance_over_protocol`: chiêu 46 lv1 (fallback thật, `skill_effect(46,1)` là `None`) 8 frame, `raw = damage_roll(min,max, seed ^ 0xA55A)`, fallback `= raw + 8`: lên 蜘蛛 lv20 (vật lý 0) mất đúng `raw + 8`; lên 金钱豹 lv20 (vật lý 19) mất đúng `(raw + 8)·81/100`.
- Kỳ vọng cũ giữ nguyên: `script_formula_damage_and_mana_apply_to_learned_active_skills_over_protocol` ca 46 trên dummy kháng 0 vẫn `base + 8`; không phải sửa kỳ vọng số nào khác.

## M-combat4 — kháng của người chơi khi quái đánh

Chiều ngược lại của M-combat2/M-combat3. Phạm vi thực thi: **chỉ kháng vật lý trên đòn đánh của quái**, vì engine hiện tại không có đòn quái nào khác.

### Ngữ nghĩa gốc đã chốt (trước khi code)

Trích `original-jxonline-minhphung/server/LINUX/Core/`. Không có `KPlayer::ReceiveDamage` riêng: người chơi là `KNpc` (`kind_player`) và đi chung `KNpc::ReceiveDamage` → `KNpc::CalcDamage` với quái.

| Điểm | Gốc | Vị trí C++ |
|---|---|---|
| Các hệ | vật lý, băng, lửa, lôi, độc; `damage_magic` có `nRes = 0` | `KNpc.cpp:2143-2285` |
| Kháng nền | `m_nXResistPerLevel[series] * level / 100` (chia nguyên C, cắt về 0), từ cột kháng của `level_add.txt`; `level <= 0` hoặc `level >= MAX_LEVEL` (150) ⇒ 0. Không qua script | `KPlayer.cpp:5929-5935`, `KPlayerSet.cpp:644-699`, `KPlayerSet.h:6` |
| Cộng từ trang bị | `magic_poisonres_p` 101, `magic_fireres_p` 102, `magic_lightingres_p` 103, `magic_physicsres_p` 104, `magic_coldres_p` 105 cộng vào hệ tương ứng; `magic_allres_p` 114 cộng vào **cả năm hệ, gồm vật lý** | `KMagicAttrib.h` (enum), `KNpcAttribModify.cpp:229-236, 321, 470, 568, 610, 764` |
| Trần | `nRes > ResistMax` ⇒ `ResistMax`, rồi `nRes > MAX_RESIST` ⇒ 95; người chơi có `BASE_*_RESIST_MAX = 75`. **Không kẹp dưới** | `KNpc.cpp:2146-2154`, `KPlayer.cpp:63-67, 5936-5940` |
| Thứ tự so với phòng ngự | `m_CurrentDefend` chỉ dùng trong `CheckHitTarget` (trúng/trượt), không trừ vào damage. Sau khi trúng: roll → `m_PhysicsArmor` (buff hấp thụ) → mana shield → **`nDamage = nDamage * (100 - nRes) / 100`** | `KNpc.cpp:2382-2389` (hit), `2135-2141` (roll), `2158-2169` (armor), `2295-2313` (shield), `2314` (kháng) |
| Sàn sau kháng | không có sàn 1; có thể ra 0; kháng âm tăng damage | `KNpc.cpp:2314` |

### Dữ liệu thật

- `settings/item/magicattrib.txt` có đủ 101 (dòng 139-143), 102 (167-171), 103 (195-199), 104 (223-226, giá trị 3..15), 105 (253-257), 114 (56-65, chỉ dây chuyền). **Không có** dòng `*resmax_p` 155-160, nên trần người chơi hiện luôn là 75.
- **Không template trang bị nào** (10 bảng được nạp vào `ItemCatalog`) có kháng cố định: cột `基础属性N类型` chỉ có 28, 29, 30, 31, 167. Kháng chỉ đến từ dòng magic. Test vì vậy dùng template tier 1 thật (đai lưng, dây chuyền) gắn dòng magic với id/giá trị đọc từ `magicattrib.txt`.

### Triển khai

- `combat.rs::tick_npcs`: sau `check_hit_target` và `damage_roll` (không đổi), damage qua `apply_resist(roll, role.stats.resistances(tables).0)` rồi mới trừ `role.stats.life`; dòng `phit` mang damage sau kháng. `tick_npcs` nhận thêm `&PlayerTables`.
- `player.rs::resistances`: kháng nền nhân theo cấp `perLevel * level / 100` (trước đây cộng nguyên hệ số bảng, ví dụ Mộc cấp 1 ra vật lý -15 / lôi +25, gốc là 0/0); trần dùng `effective_resist(total, 75)`, bỏ kẹp dưới -100. Dòng `stat` (`rphy=`…`rpois=`) dùng chung hàm này nên số hiển thị đổi theo.
- `player.rs::compute_equip_bonuses`: attrib 114 cộng thêm vào vật lý như `AllresP`.

### Test

- `player::tests::player_resistances_sum_level_base_and_real_magicattrib_rows_like_calc_damage`: Mộc cấp 20 trần trụi = (vật lý -3, băng 0, lôi 5, lửa 0, độc 0); + đai tier 1 hệ Hỏa dòng ẩn 104 = 6 ⇒ vật lý 3; + dây chuyền tier 1 dòng 114 = 2 ⇒ (5, 2, 7, 2, 2); 114 = 200 ⇒ 75 cả năm; nền theo cấp 1/7/100/149/150 ⇒ vật lý 0/-1/-15/-22/0, lôi 0/1/25/37/0.
- `listen::tests::monster_attack_is_reduced_by_player_physics_resistance_over_protocol`: 金钱豹 lv20 (roll 200..400), Mộc cấp 20, 8 frame trúng: không đai mất `raw·103/100`; `equip` đai 104 = 6 mất `raw·97/100`; `unequip` về lại `raw·103/100`. Kiểm cả HP và dòng `phit` trong reply.
- Hồi quy: không phải sửa kỳ vọng số nào của test cũ (các ca quái đánh người hiện có dùng nhân vật cấp 1 không kháng ⇒ kháng 0). Chỉ thêm tham số `tables` vào các lời gọi `tick_npcs` trong test.

### Chưa áp dụng

- **Băng, lửa, lôi, độc lên người chơi**: kháng đã tổng hợp và hiển thị nhưng không có điểm áp. Điểm duy nhất trừ `role.stats.life` do damage là `combat.rs::tick_npcs`, một lần `damage_roll(npc.min_dmg, npc.max_dmg)` vật lý; `NpcInstance` không có chiêu hay packet nguyên tố, không có trạng thái độc trên người chơi, không có PvP.
- `m_PhysicsArmor`/giáp hệ, mana shield, phản damage, `*resmax_p` (không có trong catalog và không có buff), hệ số PK: chưa có trong engine.
- Giữ nguyên hành vi cũ: trúng đòn ra 0 damage vẫn bật người chơi khỏi trạng thái ngồi (gốc chỉ `DoHurt` khi `nDamage > 0`); ngưỡng chết `life <= 0` (gốc `< 0`).

Commit local-only, chưa push.


## M-combat4-fix — hạ cận dưới tỉ lệ trúng từ 30 về 5 theo C++

- Đối chiếu `original-jxonline-minhphung/server/LINUX/Core/GameDataDef.h:129-130`: `MAX_HIT_PERCENT 95`, `MIN_HIT_PERCENT 5`; `KNpc.cpp:4515-4533` `CheckHitTarget` tính `nAR * 100 / (nAR + nDefense)` (riêng `nAR + nDefense == 0` thì gốc cho 50) rồi kẹp `[MIN_HIT_PERCENT, MAX_HIT_PERCENT]`, tung xúc xắc `g_RandPercent` = `g_Random(100) < nPercent` (`KMath.h:121-124`) — khớp `rng_percent(seed) < pct` của Rust.
- `bins/gameserver/src/combat.rs`: thêm hằng `MIN_HIT_PERCENT = 5`, `MAX_HIT_PERCENT = 95`; tách `hit_percent(ar, def)` (clamp `[5, 95]`, thay `clamp(30, 95)` cũ) và `check_hit_target` gọi lại helper đó. Không đổi công thức tỉ lệ, seed RNG, hay đường damage. AR/DV từng chiều giữ nguyên: người chơi → quái `role.stats.attack_rating()` vs `npc.def` (`listen.rs:2324`), quái → người chơi `npc.ar` vs `role.stats.defense()` (`combat.rs:733`).
- Mới `combat::tests::hit_percent_clamps_to_cpp_min_max_and_check_hit_target_uses_it`: thô <5 (0/100, 4/96) kẹp 5; 5/95 và 6/94 giữ 5/6; vùng cũ bị kẹp 30 (15/85, 29/71) nay đúng thô; 30/70, 40/60 không đổi; trần 95; đối chiếu `check_hit_target` theo seed có `rng_percent` đúng biên (4 trúng/5 trượt ở 5%, 14 trúng/15+20 trượt ở 15%, 39/40 ở 40%, 94/95 ở 95%).
- Không phải đổi setup test cũ nào: toàn bộ `cargo test --workspace` xanh (186 test gameserver, 0 fail). Ghi chú lệch còn lại ngoài phạm vi: ca `ar + def == 0` gốc cho 50%, Rust hiện cho 0 → kẹp 5%, chưa sửa ở lát này.


## M-mgr — quản lý player trong mission và bảng `PlayerIndex`

### Ngữ nghĩa gốc đã chốt

Trích `original-jxonline-minhphung/shared/Core/Src/` và header thật `server clone/server1/script/missions/宋金战场pk战/宋金战场头文件.lua` (chỉ đọc).

| Điểm | Gốc | Vị trí |
|---|---|---|
| `AddMSPlayer` | 3 tham số `(mission, playerIndex, group)`; 2 tham số `(mission, group)` lấy player từ global `PlayerIndex`. Bỏ qua khi `mission < 0`, `index <= 0`, `group < 0`, mission chưa tồn tại trong subworld của script, hoặc slot trống (`m_dwID == 0`). Không tạo mission | `ScriptFuns.cpp` `LuaAddMissionPlayer`, `KMission.h` `AddPlayer` |
| Xoá player | Tên đăng ký trong gốc là **`DelMSPlayer`** (comment trong C++ ghi `RemoveMSPlayer`, script server1 gọi `DelMSPlayer`). Cùng cách đọc tham số; `group` không tham gia tìm, xoá theo `PlayerIndex` | `ScriptFuns.cpp` `LuaRemoveMissionPlayer`, bảng đăng ký `{"DelMSPlayer", LuaRemoveMissionPlayer}` |
| Mission đích | id là tham số tường minh; subworld lấy từ global `SubWorldIndex` gán lúc bắt đầu lượt chạy, `NewWorld` giữa lượt không đổi nó | `GetSubWorldIndex`, `KPlayer::ExecuteScript` |
| `GetMSIdxGroup` | `(mission, dataIndex)` → group của phần tử có data index đó, 0 nếu không có | `LuaGetPlayerMissionGroup` |
| `GameOver` | **Không phải hàm engine**: là hàm Lua của header. Duyệt `GetNextPlayer(1, idx, 0)`, gán `PlayerIndex = pidx`, trả camp, `SetLogoutRV(0)`, đặt điểm hồi sinh, `NewWorld(44, …)` theo group. Nó không xoá mission; gốc xoá mission ở `CloseMission` (chạy `EndMission` của script → `EndMission` gọi `GameOver()` → `StopMission` + `Remove`) | header dòng 65-105, `LuaCloseMission` |
| Luồng gia nhập | `InitMission` chỉ mở báo danh (timer 4, `MS_STATE = 1`). `AddMSPlayer(1,1)` / `AddMSPlayer(1,2)` được gọi từ `SJ_JoinS` / `SJ_JoinJ` của header (NPC chủ quản gọi khi nộp phí hoặc khi `CheckLastBattle` cho vào lại) | header dòng 223-273 |
| `PlayerIndex` | Slot trong `Player[MAX_PLAYER]`, bắt đầu từ 1, cấp ở `KPlayerSet::Add`, trả ở `RemoveQuiting`/`RemoveLoginTimeOut` (đồng thời `m_MissionArray.RemovePlayer(nIndex)`). **Không phải slot trống thấp nhất**: `KLinkArray::Insert` chèn vào đầu free list nên slot vừa trả được dùng lại trước (LIFO); lúc đầu ra 1, 2, 3… | `KPlayerSet.cpp:46-53,109,143-170,376-410`, `KLinkArray.cpp` `Insert` |
| Global theo loại lượt chạy | talk/choose/trap/timer nhân vật: `KPlayer::ExecuteScript` gán `PlayerIndex`, `PlayerId`, `SubWorldIndex`. Obj: `KObj::ExecScript` gán `PlayerIndex`, `PlayerId`, `ObjIndex`. Timer mission: `KMission::ExecuteScript` chỉ gán `SubWorldIndex`, không gán `PlayerIndex` | `KPlayer.cpp:4620-4730`, `KObj.cpp:1167-1199`, `KMission.cpp` |

### Mô hình Rust

- `lua_vm::PlayerDirectory` nằm trong `MissionState` (field của `World`, cùng mutex `missions`): index → (account, character_id, name). `MissionState::bind_player` cấp slot ở `selectchar`/`enter` (`listen.rs::select_role`), và cấp lười trước lượt chạy script của role dựng thẳng vào map `accounts`. `release_player` chạy ở `close_session` (logout, quit, mất kết nối): trả slot theo LIFO và xoá index khỏi mọi mission. Đổi nhân vật trong cùng account trả slot cũ rồi cấp mới.
- Mỗi lượt chạy tra index của chính role qua tên trong view và gán global `PlayerIndex` trước khi nạp script. Timer mission chạy với view không tên nên không có `PlayerIndex`, như gốc. Chữ ký `run_script*` và `ScriptWorldEnv` không đổi.
- `Mission.players` mang `data_index` tăng dần, nên `GetNextPlayer` giữ thứ tự gia nhập và không nhảy người khi `DelMSPlayer` ngay trong vòng lặp. Khoá world của các hàm mission chốt ở đầu lượt chạy (tương đương `SubWorldIndex`).
- Đã đăng ký: `AddMSPlayer`, `DelMSPlayer`, `RemoveMSPlayer` (alias), `GetMSIdxGroup`. `AddMSPlayer` chống trùng theo index (gốc không chống trùng).
- `GetName` / `SetLogoutRV`: index của role online khác caller → tên role đó / ghi `logout_rv` lên role đó (qua `ScriptOutcome::logout_rv_writes`, khớp cả account lẫn character_id); slot đã trả → `""` / không ghi ai; index của caller hoặc index chưa từng cấp → giữ hành vi M5.2-fix. `logout_rv` vẫn chỉ là trường in-memory trên stats, không thêm cột DB.
- `Msg2MSAll` chuyển người nhận từ index sang role qua directory (trước đây so index với `character_id`).

### Header đã port

- `data/server/宋金战场头文件.lua` (UTF-8 BOM, CRLF). Ba script 宋金 trong repo gọi `Include("宋金战场头文件.lua")` bằng tên trần, `DataRoot` phân giải từ gốc `data/server`, nên file đặt ở gốc; không sửa ba script.
- Chuỗi TCVN3 giải bằng `TCVN3_TABLE` của `vi_overlay.rs` (0 byte ngoài bảng), comment GBK giữ chữ Hán.
- Giữ: toàn bộ hằng, `sj_aryItems`, `GameOver`, `SJ_JoinS`, `SJ_JoinJ`, `CheckLastBattle`, `GetMinAndSec`, `CheckShowKing`.
- Cắt cả hàm: `WinBonus` (thưởng, repute, lead exp), `ShowTheKing` (`HideNpc`, `Msg2MSGroup`, tin toàn server), `CheckGoFight` (gọi `RunMission(1)` chưa có), `GiveBackBonus` (gọi `Earn` dưới `PlayerIndex` của người khác; `Earn` chưa tra role đích nên sẽ cộng tiền N lần cho caller).
- Cắt từng dòng trong hàm giữ lại (hàm engine chưa có): `SetCreateTeam`, `SetDeathScript`, `SetPunish`, `SetPKFlag`, `ForbidChangePK`, `LeaveTeam`, `SetTempRevPos`. **Cập nhật M-songjin4:** `SetDeathScript` đã được cài và khôi phục đúng 4 dòng server1 (`GameOver` xóa, `SJ_JoinS/J` đăng ký); các dòng còn lại vẫn cắt/backlog.

### Lớp nào thắng ở `GameOver`

`run_script_with_env` gọi `register_jx_api` (đặt global `GameOver` = hook Rust) **trước** `exec_chunk` của script. `Include` header chạy trong `exec_chunk` và định nghĩa `function GameOver()`, ghi đè global: **hàm Lua của header thắng**. Script không Include header (hoặc Include hỏng) vẫn gặp hook Rust, hook này đóng mission như M5.2.

### Test

- `lua_vm::tests::real_songjin_header_loads_and_drives_add_del_ms_player_and_game_over`: header thật nạp không lỗi, hằng và hàm sẵn sàng; `SJ_JoinS`/`SJ_JoinJ` đưa hai role vào đúng group; chống trùng, index offline và mission chưa có đều no-op; `DelMSPlayer` 3 tham số và `RemoveMSPlayer` 2 tham số; `GameOver` của header duyệt đủ hai người kể cả khi `NewWorld(44)` ở người đầu; không có header thì hook Rust đóng mission.
- `lua_vm::tests::getname_and_set_logout_rv_resolve_another_role_through_player_index`: `OnLeave` của script thật trong repo với `RoleIndex` của B → tên B, ghi B, không ghi A; index của chính A; index đã trả.
- `lua_vm::tests::player_directory_allocates_from_one_reuses_last_freed_and_leaves_missions`, `lua_vm::tests::mission_player_removal_keeps_data_indexes_stable_while_iterating`.
- `listen::tests::mission_players_added_over_protocol_resolve_by_player_index_and_leave_on_logout`: đăng nhập thật, script NPC của A thêm A rồi B (B có index nhỏ hơn, `character_id` khác index), duyệt ra A/1 B/2; `Msg2MSAll` tới A, B, không tới C; timer mission ghi `logout_rv` lên B; B logout rời mission, D nhận lại slot của B mà không thừa hưởng mission.
- Test M5.2/M5.2-fix xanh nguyên văn, không đổi kỳ vọng nào.

### Giới hạn còn lại

- Chỉ `GetName` và `SetLogoutRV` tra role theo `PlayerIndex`. `SetFightState`, `NewWorld`, `SetRevPos`, `SetCurCamp`, `GetCamp`, `SetTaskTemp`, `Earn`, `Msg2Player`… vẫn tác động lên view của caller. Vì vậy `GameOver` của header duyệt đúng người và tắt `logout_rv` đúng người, nhưng trả camp / hồi sinh / warp về world 44 hiện rơi vào caller; `RunMission` chỉ bật `fight_state` cho caller. Cần một lát riêng trước khi mở chiến trường cho người chơi.
- `CloseMission` vẫn như M5.2: xoá mission, không chạy `EndMission` như gốc.
- `DelMSPlayer`, logout và đổi world không gọi `OnLeave`; đổi world không tự rời mission (gốc rời ở `KNpc::ChangeWorld`).
- `PlayerId`, `ObjIndex`, `SubWorldIndex` chưa gán thành global Lua.
- Ghi `logout_rv` chéo role có thể bị đè nếu role đích đang có lượt script chạy dở từ snapshot stats cũ (cùng mô hình snapshot/ghi lại sẵn có của `run_role_script`).

Commit local-only, chưa push.

## T3-1 — trainer dạy chiêu ReqLevel 21..30 theo cấp cho 10 phái

### Tập đích (suy từ `data/server/settings/Skills.txt` của repo, lập trước khi sửa script)

Quy tắc như T2-3a: id trong dải liên tục của phái, nay lấy `21 ≤ ReqLevel ≤ 30`. Loại trừ của T2-3a không chạm khoảng này (mọi chiêu `取消` có Req 10, id 94 và 53 có Req 0). Trong cả 10 dải, mọi chiêu rơi vào 21..30 đều có Req đúng 30.

| Phái (dải) | Chiêu Req 21..30: id tên (Req, SkillStyle) | Đã có từ nhập môn | Trainer dạy thêm ở lát này |
|---|---|---|---|
| Thiếu Lâm (3–21) | 14 行龙不雨 (30, 0); 15 不动明王咒 (30, 0); 16 罗汉阵 (30, 2) | 14 (học ở lv10) | 15, 16 — 方丈玄因 world 109 `路人_方丈玄因.lua` |
| Thiên Vương (23–42) | 34 惊雷斩 (30, 0); 35 阳关三叠 (30, 1); 36 天王战意 (30, 2) | — | 34, 35, 36 — 王佐 world 60 `twnpc02.lua` |
| Đường Môn (43–59) | 50 追心箭 (30, 0, EqtLimit 101, HorseLimit 1); 51 青木功 (30, 3, EqtLimit -2); 52 暗雷机关 (30, 4, EqtLimit -2) | — (54–56 Req 40, 57–59 Req 50, 53 Req 0: ngoài khoảng) | 50, 51, 52 — đệ tử Ba Lăng `巴陵县_唐门弟子对话.lua` |
| Ngũ Độc (60–76) | 68 幽冥骷髅 (30, 0); 69 无形蛊 (30, 2); 70 赤炎蚀天 (30, 2) | — | 68, 69, 70 — 桑珠 world 186 `路人_桑珠.lua` |
| Nga Mi (77–94) | 85 一叶知秋 (30, 0); 86 流水 (30, 2); 87 冰心诀 (30, 3) | — | 85, 86, 87 — 妙隐 world 16 `emnpc07.lua` (`emnpc09` giữ nguyên, chỉ dạy 82) |
| Thúy Yên (95–114) | 105 雨打梨花 (30, 0); 106 冰踪雾影 (30, 4); 107 摄心术 (30, 0) | — | 105, 106, 107 — 尹含烟 world 161 `路人_尹含烟.lua` |
| Cái Bang (115–130) | 122 见人伸手 (30, 0); 123 奎木星照 (30, 0); 124 打狗阵 (30, 2) | 122 (học ở lv10) | 123, 124 — 何人我 world 115 `路人_何人我.lua` |
| Thiên Nhẫn (131–150) | 141 烈火情天 (30, 0); 142 偷天换日 (30, 0); 143 厉魔夺魂 (30, 2); 144 明尊本生 (30, 3) | — | 141, 142, 143, 144 — 火堂堂主 world 49 `trnpc02.lua` |
| Võ Đang (151–166) | 158 剑飞惊天 (30, 0, EqtLimit 0); 159 七星阵 (30, 2); 160 梯云纵 (30, 3) | — | 158, 159, 160 — 道一真人 world 84 `wdnpc02.lua` |
| Côn Lôn (167–184) | 176 狂风骤电 (30, 0); 177 百川汇海 (30, 2); 178 一气三清符 (30, 0) | — (nhập môn có 179 nhưng Req 40) | 176, 177, 178 — 小寒 world 131 `路人_小寒.lua` |

Tổng 31 chiêu trong khoảng, 2 đã có từ nhập môn (14, 122), 29 chiêu thêm vào bảng trainer. `EqtLimit`/`HorseLimit` là điều kiện lúc dùng chiêu, không phải điều kiện học; trainer chỉ xét phái, cấp và `HaveMagic == -1` như cũ. Các chiêu không ghi `EqtLimit` trong bảng có `EqtLimit -2`.

### Thay đổi

- 10 script trainer ở bảng trên: chỉ thêm dòng `{id, 30, tên}` vào cuối `tbSkill` và tăng cận `for i = 1, N`. Vá bằng bytes, giữ GB18030 (`twnpc02`, `wdnpc02`, đệ tử Đường Môn) hoặc UTF-8+BOM (7 file còn lại), CRLF, `encode(decode(x)) == x`. Cơ chế, câu thoại, tiền tố thông báo không đổi.
- `data/vi/overlay.tsv`: thêm 29 khóa tên chiêu (tiền tố `学会<phái>技能` dùng lại, không thêm). Tên Việt là Hán-Việt theo chữ Hán của repo, lát này không đối chiếu TCVN3 của server1.
- Không sửa engine, combat, map data, `emnpc09`, script tuyển phái khác Đường Môn.

### Test

- `lua_vm::tests::home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction` (mở rộng): tập kỳ vọng từ `Skills.txt` nay tới Req 30 (trừ chiêu Req>20 do nhập môn cấp), chạy từng cấp 1..30; nhập môn thật + trainer ở lv10, lv20, lv29 (không thêm gì so với lv20), lv30; người phái khác/không phái ở lv60 không học.
- `lua_vm::tests::trainers_open_every_req_21_to_30_skill_at_its_req_level_for_all_ten_factions` (mới, gồm Đường Môn): ghim tập 21..30 từng phái so với `Skills.txt`; lv21..29 không học chiêu đích, lv30 học đúng tập đích với thông báo không chữ Hán; 14 và 122 đến từ nhập môn, không có dòng trong bảng trainer; mỗi chiêu Req≤30 của dải có đúng một bản; nói lại không thêm; 9 phái khác và người chưa có phái ở lv30 không học chiêu đích.
- `listen::tests::baling_recruit_then_cai_bang_home_trainer_teaches_req_30_skills_at_lv30_and_survives_relog` (mới, giao thức): nhập Cái Bang qua NPC thật ở Ba Lăng, `talk` 何人我 của world 115 đã nạp: lv29 chưa có 123/124, lv30 học đúng 123, 124; DB lưu đủ 115–124; logout + đăng nhập lại còn nguyên, nói lại không nhân đôi.
- Fail-trước: ba test trên rớt khi chạy với script chưa vá, xanh sau khi vá. Các khẳng định Req≤20 hiện có giữ nguyên.

### Ghi nhận từ verifier M-mgr (MINOR, chỉ ghi tài liệu, không sửa hành vi trong T3-1)

Không điểm nào ảnh hưởng test trainer của lát này. Đối chiếu `original-jxonline-minhphung/shared`.

- (a) **Thứ tự `GetNextPlayer` ngược gốc.** `KLinkArray::Insert` (`Engine/Src/KLinkArray.cpp:55-58`) chèn node mới ngay sau đầu danh sách, `KMission::GetNextPlayer` (`Core/Src/KMission.h:193`) đi theo `m_UseIdx.GetNext`, nên gốc duyệt từ người vào sau cùng. Bản Rust (`MissionState::next_player`) duyệt theo thứ tự vào. Câu “`GetNextPlayer` giữ thứ tự gia nhập” ở mục M-mgr mô tả hành vi Rust, không phải hành vi gốc.
- (b) **`DelMSPlayer` trong vòng lặp.** Ở gốc `KLinkArray::Remove` đặt `nNext = 0` cho node bị xoá (`KLinkArray.cpp:39`), nên `GetNextPlayer(idx vừa xoá)` trả 0 và vòng dừng ngay. Bản Rust duyệt tiếp; `lua_vm::tests::mission_player_removal_keeps_data_indexes_stable_while_iterating` (kỳ vọng `123#0`) đang khẳng định hành vi lệch này.
- (c) **`GetMSIdxGroup` trên ô đã xoá.** Gốc `GetMissionPlayer_GroupId` (`KMission.h:386`) đọc thẳng `m_Data[idx]`, không kiểm ô còn dùng, nên trả group cũ còn sót. Bản Rust (`MissionState::player_group`) trả 0.
- (d) **`AddMSPlayer` lần hai với group khác.** Gốc `KMission::AddPlayer` (`KMission.h:320-326`) luôn lấy ô mới qua `FindFree`, không tìm trùng, nên thêm một bản trùng mang group mới. Bản Rust (`MissionState::add_online_player`) chống trùng theo index và giữ group cũ.
- (e) **Cho lát nối `CloseMission`/`EndMission` sau này:** theo gốc, `LuaCloseMission` (`ScriptFuns.cpp:3945-3968`) chạy `EndMission` của script mission **trước**, rồi mới `StopMission`, rồi gỡ mission khỏi `m_MissionArray`. Không cài trong T3-1.

### Gate / phạm vi

`cargo test -q --workspace` chạy trực tiếp: exit 0, 0 failed (client 96, gameserver 193, còn lại 15, 7, 2, 1, 14, 10). `~/harness/gates/verify.sh .` chạy ở bước riêng trước commit. Commit **local-only, chưa push**.

## T3-2 — trainer dạy chiêu ReqLevel 31..40 theo cấp cho 10 phái

### Tập đích (suy từ `data/server/settings/Skills.txt` của repo, lập trước khi sửa script)

Quy tắc như T2-3a/T3-1: id trong dải liên tục của phái, nay lấy `31 ≤ ReqLevel ≤ 40`. Loại trừ cũ không chạm khoảng này (mọi chiêu `取消` có Req 10, id 94 và 53 có Req 0). Trong cả 10 dải, mọi chiêu rơi vào 31..40 đều có Req đúng 40.

| Phái (dải) | Chiêu Req 31..40: id tên (Req, SkillStyle) | Đã có từ nhập môn | Trainer dạy thêm ở lát này |
|---|---|---|---|
| Thiếu Lâm (3–21) | 17 龙爪虎抓 (40, 1, HorseLimit 1); 18 慧眼咒 (40, 0) | — | 17, 18 — 方丈玄因 world 109 `路人_方丈玄因.lua` |
| Thiên Vương (23–42) | 37 泼风斩 (40, 1, HorseLimit 1); 38 盘古九式 (40, 1, HorseLimit 1); 39 沾衣十八跌 (40, 2) | — | 37, 38, 39 — 王佐 world 60 `twnpc02.lua` |
| Đường Môn (43–59) | 54 漫天花雨 (40, 0, HorseLimit 1); 55 淬毒术 (40, 2); 56 寒霜机关 (40, 4) | — | 54, 55, 56 — đệ tử Ba Lăng `巴陵县_唐门弟子对话.lua` |
| Ngũ Độc (60–76) | 71 天罡地煞手 (40, 0, HorseLimit 1); 72 穿心毒刺 (40, 2); 73 万蛊蚀心 (40, 2) | — | 71, 72, 73 — 桑珠 world 186 `路人_桑珠.lua` |
| Nga Mi (77–94) | 88 不灭不绝 (40, 0, HorseLimit 1); 89 梦蝶 (40, 2); 90 迷踪幻影 (40, 4) | — | 88, 89, 90 — 妙隐 world 16 `emnpc07.lua` (`emnpc09` giữ nguyên, chỉ dạy 82) |
| Thúy Yên (95–114) | 108 牧野流星 (40, 0, HorseLimit 1); 109 雪影 (40, 2); 110 五行遁 (40, 0) | — | 108, 109, 110 — 尹含烟 world 161 `路人_尹含烟.lua` |
| Cái Bang (115–130) | 125 天下无狗 (40, 0, HorseLimit 1); 126 金乌映雪 (40, 0); 127 滑不留手 (40, 3) | — | 125, 126, 127 — 何人我 world 115 `路人_何人我.lua` |
| Thiên Nhẫn (131–150) | 145 弹指烈焰 (40, 0, HorseLimit 1); 146 五行阵 (40, 2); 147 玄冥吸星 (40, 0) | — | 145, 146, 147 — 火堂堂主 world 49 `trnpc02.lua` |
| Võ Đang (151–166) | 161 两仪心法 (40, 3); 162 玄一无象 (40, 0, HorseLimit 1); 163 人剑合一 (40, 2) | — | 161, 162, 163 — 道一真人 world 84 `wdnpc02.lua` |
| Côn Lôn (167–184) | 179 狂雷震地 (40, 0, HorseLimit 1); 180 独犀辟邪 (40, 2); 181 弃心符 (40, 0) | 179 (học ở lv10) | 180, 181 — 小寒 world 131 `路人_小寒.lua` |

Tổng 29 chiêu trong khoảng, 1 đã có từ nhập môn (179), 28 chiêu thêm vào bảng trainer. Cả 29 chiêu có `EqtLimit -2`; chiêu không ghi `HorseLimit` trong bảng có `HorseLimit 0`. Không có trường hợp nào cần đổi quy tắc: chiêu bị động (`SkillStyle 3`: 127, 161), bẫy/loại 4 (56, 90), hỗ trợ (`SkillStyle 2`) và chiêu cận chiến (`SkillStyle 1`: 17, 37, 38) đều cùng loại với chiêu đã dạy qua trainer ở T2-3a/T3-1 (ví dụ 48, 144, 160 bị động; 46, 49, 52, 106 loại 4; 11, 32, 35 loại 1). `HorseLimit` là điều kiện lúc dùng chiêu, không phải điều kiện học; trainer vẫn chỉ xét phái, cấp và `HaveMagic == -1`.

### Thay đổi

- 10 script trainer ở bảng trên: chỉ thêm dòng `{id, 40, tên}` vào cuối `tbSkill` và tăng cận `for i = 1, N`. Vá bằng bytes, giữ GB18030 (`twnpc02`, `wdnpc02`, đệ tử Đường Môn) hoặc UTF-8+BOM (7 file còn lại), CRLF. Dòng Req≤30, cơ chế, câu thoại, tiền tố thông báo không đổi; `emnpc09` không đổi.
- `data/vi/overlay.tsv`: thêm 28 khóa tên chiêu (551 → 579 mục; tiền tố thông báo dùng lại). Tên Việt là Hán-Việt theo chữ Hán của repo, `幻影` dịch “Ảo Ảnh” cho khớp `幻影飞狐` đã có; lát này không đối chiếu TCVN3 của server1.
- Không sửa engine, combat, map data. `HANDOFF.md` không có câu nào nói trainer chỉ dạy tới Req30 nên không sửa.

### Test

- `lua_vm::tests::home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction` (mở rộng): tập kỳ vọng từ `Skills.txt` nay tới Req 40, chạy từng cấp 1..40; nhập môn thật + trainer ở lv10, 20, 29, 30, 39 (không thêm gì so với lv30), 40. Phần 31..40 không có danh sách id trong test, chỉ có cờ `teaches_req_31_to_40` (false riêng cho `emnpc09`).
- `lua_vm::tests::trainers_open_every_req_21_to_40_skill_at_its_req_level_for_all_ten_factions` (mở rộng và đổi tên từ `..._21_to_30_...`, gồm Đường Môn): giữ nguyên tập 21..30 đã ghim của T3-1; tập 31..40 suy từ `Skills.txt`, chiêu nhập môn tách theo `BALING_FACTION_CASES`; đi từng cấp 31..40 khẳng định chỉ học chiêu có `ReqLevel` đúng cấp đó, lv40 mỗi chiêu Req≤40 của dải có đúng một bản, lv40/lv60 nói lại không thêm; 9 phái khác và người chưa có phái ở lv40 không học chiêu đích nào.
- `listen::tests::baling_recruit_then_cai_bang_home_trainer_teaches_req_40_skills_at_lv40_and_survives_relog` (mới, giao thức): nhập Cái Bang qua NPC thật ở Ba Lăng, `talk` 何人我 của world 115 đã nạp: lv39 chỉ có 115–124, lv40 học đúng 125, 126, 127; DB lưu đủ 115–127; logout + đăng nhập lại còn nguyên, nói lại không nhân đôi. Test giao thức mốc 30 của T3-1 giữ nguyên.
- Fail-trước: ba test trên rớt khi chạy với script chưa vá (thiếu dòng 37, thiếu dòng 17, lv40 học 0 thay vì 3), xanh sau khi vá.

### Gate / phạm vi

`cargo test -q --workspace` chạy trực tiếp: exit 0, 0 failed (client 96, gameserver 194, còn lại 15, 7, 2, 1, 14, 10). `~/harness/gates/verify.sh .` chạy ở bước riêng trước commit. Commit **local-only, chưa push**.

## T3-3 — trainer dạy chiêu ReqLevel 41..50 theo cấp cho 10 phái

### Tập đích (suy từ `data/server/settings/Skills.txt` của repo, lập trước khi sửa script)

Quy tắc như T2-3a/T3-1/T3-2: id trong dải liên tục của phái, nay lấy `41 ≤ ReqLevel ≤ 50`. Loại trừ cũ không chạm khoảng này (mọi chiêu `取消` có Req 10, id 94 và 53 có Req 0); thêm một loại trừ: id được dòng khác trỏ tới ở cột `VanishedSkillId` (chiêu con phát sinh). Trong cả 10 dải, mọi chiêu đích rơi vào 41..50 đều có Req đúng 50. Các chiêu Req 60 của dải (21, 42, 76, 92, 111, 128, 150, 166, 182) ngoài khoảng.

| Phái (dải) | Chiêu Req 41..50: id tên (Req, SkillStyle) | Đã có từ nhập môn | Trainer dạy thêm ở lát này |
|---|---|---|---|
| Thiếu Lâm (3–21) | 19 摩诃无量 (50, 0); 20 狮子吼 (50, 0) | — | 19, 20 — 方丈玄因 world 109 `路人_方丈玄因.lua` |
| Thiên Vương (23–42) | 40 断魂刺 (50, 1, HorseLimit 1); 41 血战八方 (50, 1, HorseLimit 1) | — | 40, 41 — 王佐 world 60 `twnpc02.lua` |
| Đường Môn (43–59) | 57 冰魄寒光 (50, 2); 58 天罗地网 (50, 0, EqtLimit 102); 59 九宫地煞 (50, 4) | — | 57, 58, 59 — đệ tử Ba Lăng `巴陵县_唐门弟子对话.lua` |
| Ngũ Độc (60–76) | 74 朱蛤青冥 (50, 0, HorseLimit 1); 75 五毒奇经 (50, 3) | — | 74, 75 — 桑珠 world 186 `路人_桑珠.lua` |
| Nga Mi (77–94) | 91 佛光普照 (50, 0, HorseLimit 1); 93 慈航普渡 (50, 0) | — (94 cùng tên, Req 0, vẫn loại) | 91, 93 — 妙隐 world 16 `emnpc07.lua` (`emnpc09` giữ nguyên, chỉ dạy 82) |
| Thúy Yên (95–114) | 113 浮云散雪 (50, 0, HorseLimit 1); 114 冰骨雪心 (50, 3) | — | 113, 114 — 尹含烟 world 161 `路人_尹含烟.lua` |
| Cái Bang (115–130) | 129 化险为夷 (50, 0); 130 醉蝶狂舞 (50, 2) | — | 129, 130 — 何人我 world 115 `路人_何人我.lua` |
| Thiên Nhẫn (131–150) | 148 七杀神拳 (50, 0, EqtLimit -1, HorseLimit 1); 149 蚀骨血刃 (50, 2) | — | 148, 149 — 火堂堂主 world 49 `trnpc02.lua` |
| Võ Đang (151–166) | 164 剥及而复 (50, 0, HorseLimit 1); 165 无我无剑 (50, 0, HorseLimit 1) | — | 164, 165 — 道一真人 world 84 `wdnpc02.lua` |
| Côn Lôn (167–184) | 183 岁月无情符 (50, 0); 184 金蝉脱壳 (50, 2) | — (nhập môn 179 là Req 40, không thuộc khoảng này) | 183, 184 — 小寒 world 131 `路人_小寒.lua` |

Tổng 21 chiêu trong khoảng, không chiêu nào đã có từ nhập môn, cả 21 thêm vào bảng trainer. Chiêu không ghi `EqtLimit` trong bảng có `EqtLimit -2`, không ghi `HorseLimit` có `HorseLimit 0`.

Loại id 112 `碧海潮生b`: trong `Skills.txt` nó là chiêu con phát sinh của 111 `碧海潮生` (`VanishedEvent=1`, `VanishedSkillId=112`), `SkillDesc=0`, tên có hậu tố `b`. Trong C++ gốc (`KSkills.cpp:515-542`), khi đạn biến mất engine lấy chiêu sự kiện từ bảng toàn cục `g_SkillManager.GetSkill(nEventSkillId, nEventSkillLevel)` rồi `CastMissles`, không tra danh sách chiêu của người chơi, nên trainer không dạy 112 dù Req 50. Chiêu gốc 111 có Req 60, để lát mở rộng Req 51..60 xử lý.

### Thay đổi

- 10 script trainer ở bảng trên: chỉ thêm dòng `{id, 50, tên}` vào cuối `tbSkill` và tăng cận `for i = 1, N`. Vá bằng bytes, giữ GB18030 (`twnpc02`, `wdnpc02`, đệ tử Đường Môn) hoặc UTF-8+BOM (7 file còn lại), CRLF; kiểm `encode(decode(x)) == x` và gỡ phần thêm thì ra đúng bytes cũ. Dòng Req≤40, cơ chế, câu thoại, tiền tố thông báo không đổi; `emnpc09` không đổi.
- `data/vi/overlay.tsv`: thêm 21 khóa tên chiêu (579 → 600 mục; tiền tố thông báo dùng lại). Tên Việt là Hán-Việt theo chữ Hán của repo; lát này không đối chiếu TCVN3 của server1.
- Không sửa engine, combat, map data. `HANDOFF.md` không có câu nào nói trainer chỉ dạy tới Req40 nên không sửa.

### Test

- `lua_vm::tests::home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction` (mở rộng): tập kỳ vọng từ `Skills.txt` nay tới Req 50, chạy từng cấp 1..50; nhập môn thật + trainer ở lv10, 20, 29, 30, 39, 40, 49 (không thêm gì so với lv40), 50.
- `lua_vm::tests::trainers_open_every_req_21_to_50_skill_at_its_req_level_for_all_ten_factions` (mở rộng và đổi tên từ `..._21_to_40_...`, gồm Đường Môn): tập 31..50 suy từ `Skills.txt`, loại mọi id xuất hiện ở cột `VanishedSkillId` của skill khác (cùng predicate với test trên), ghim Thúy Yên 41..50 = {113, 114} và tổng 41..50 = 21; đi từng cấp 31..50 khẳng định chỉ học chiêu có `ReqLevel` đúng cấp đó; tại lv40 và lv50 mỗi chiêu Req≤cấp của dải có đúng một bản và không có chiêu vượt cấp; lv50/lv60 nói lại không thêm; 9 phái khác và người chưa có phái ở lv50 không học chiêu đích.
- `listen::tests::baling_recruit_then_cai_bang_home_trainer_teaches_req_50_skills_at_lv50_and_survives_relog` (mới, giao thức): nhập Cái Bang qua NPC thật ở Ba Lăng, `talk` 何人我 của world 115 đã nạp: lv49 chỉ có 115–127 (chưa có 129, 130), lv50 học đúng 129, 130 với thông báo tên Việt; DB lưu đủ; logout + đăng nhập lại còn nguyên, nói lại không nhân đôi. Test giao thức mốc 30 và 40 giữ nguyên.
- Fail-trước: ba test trên rớt khi chạy với script chưa vá, xanh sau khi vá.

### Gate / phạm vi

`cargo test -q --workspace` chạy trực tiếp: exit 0, 0 failed (client 96, gameserver 195, còn lại 15, 7, 2, 1, 14, 10). `~/harness/gates/verify.sh .` chạy ở bước riêng trước commit. Commit **local-only, chưa push**.

## T3-4 — trainer dạy chiêu ReqLevel 51..60 theo cấp cho 10 phái

### Tập đích (suy từ `data/server/settings/Skills.txt` của repo, lập trước khi sửa script)

Quy tắc như T2-3a/T3-1/T3-2/T3-3: id trong dải liên tục của phái, nay lấy `51 ≤ ReqLevel ≤ 60`, bỏ tên chứa `取消`, id 94 và mọi id được dòng khác trỏ tới ở cột `VanishedSkillId`. Trong cả 10 dải, mọi chiêu đích rơi vào 51..60 đều có Req đúng 60.

| Phái (dải) | Chiêu Req 51..60: id tên (Req, SkillStyle) | Đã có từ nhập môn | Trainer dạy thêm ở lát này |
|---|---|---|---|
| Thiếu Lâm (3–21) | 21 易筋经 (60, 3) | — | 21 — 方丈玄因 world 109 `路人_方丈玄因.lua` |
| Thiên Vương (23–42) | 42 金钟罩 (60, 2) | — | 42 — 王佐 world 60 `twnpc02.lua` |
| Đường Môn (43–59) | không có chiêu 51..60 trong dải (dải kết thúc ở 57–59 Req 50) | — | không thêm; đệ tử Ba Lăng `巴陵县_唐门弟子对话.lua` giữ nguyên |
| Ngũ Độc (60–76) | 76 移花接玉 (60, 2) | — | 76 — 桑珠 world 186 `路人_桑珠.lua` |
| Nga Mi (77–94) | 92 佛心慈佑 (60, 2) | — | 92 — 妙隐 world 16 `emnpc07.lua` (`emnpc09` giữ nguyên, chỉ dạy 82) |
| Thúy Yên (95–114) | 111 碧海潮生 (60, 0, HorseLimit 1) | — | 111 — 尹含烟 world 161 `路人_尹含烟.lua` |
| Cái Bang (115–130) | 128 亢龙有悔 (60, 0, HorseLimit 1) | — | 128 — 何人我 world 115 `路人_何人我.lua` |
| Thiên Nhẫn (131–150) | 150 天魔解体 (60, 2) | — | 150 — 火堂堂主 world 49 `trnpc02.lua` |
| Võ Đang (151–166) | 166 太极神功 (60, 3) | — | 166 — 道一真人 world 84 `wdnpc02.lua` |
| Côn Lôn (167–184) | 182 五雷正法 (60, 0, HorseLimit 1) | — | 182 — 小寒 world 131 `路人_小寒.lua` |

Tổng 9 chiêu trong khoảng, không chiêu nào đã có từ nhập môn, cả 9 thêm vào bảng trainer. Cả 9 có `EqtLimit -2`; chiêu không ghi `HorseLimit` trong bảng có `HorseLimit 0`. 111 `碧海潮生` là chiêu gốc (`VanishedSkillId=112`) nên được dạy ở lv60; 112 `碧海潮生b` là chiêu con phát sinh, vẫn không dạy ở bất kỳ mốc nào.

### Thay đổi

- 9 script trainer ở bảng trên (Đường Môn không đổi): chỉ thêm một dòng `{id, 60, tên}` vào cuối `tbSkill` và tăng cận `for i = 1, N` thêm 1. Vá bằng bytes, giữ GB18030 (`twnpc02`, `wdnpc02`) hoặc UTF-8+BOM (7 file còn lại), CRLF; kiểm `encode(decode(x)) == x` và gỡ phần thêm thì ra đúng bytes cũ. Dòng Req≤50, cơ chế, câu thoại, tiền tố thông báo không đổi; `emnpc09` không đổi.
- `data/vi/overlay.tsv`: thêm 9 khóa tên chiêu (600 → 609 mục; tiền tố thông báo dùng lại). Tên Việt là Hán-Việt theo chữ Hán của repo; lát này không đối chiếu TCVN3 của server1.
- Không sửa engine, combat, map data. `HANDOFF.md` không có câu nào nói trainer chỉ dạy tới Req50 nên không sửa.

### Test

- `lua_vm::tests::home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction` (mở rộng): tập kỳ vọng từ `Skills.txt` nay tới Req 60, chạy từng cấp 1..60; nhập môn thật + trainer ở các mốc cũ tới lv50, thêm lv59 (không thêm gì so với lv50) và lv60.
- `lua_vm::tests::trainers_open_every_req_21_to_60_skill_at_its_req_level_for_all_ten_factions` (mở rộng và đổi tên từ `..._21_to_50_...`, gồm Đường Môn): tập 31..60 suy từ `Skills.txt`, cùng predicate với test trên (`取消`, 94, 53, `vanished_child_skill_ids`); ghim tổng 51..60 = {21, 42, 76, 92, 111, 128, 150, 166, 182}, Đường Môn rỗng, Thúy Yên = {111}; đi từng cấp 31..60 khẳng định chỉ học chiêu có `ReqLevel` đúng cấp đó; tại lv40, lv50, lv60 mỗi chiêu Req≤cấp của dải có đúng một bản và không có chiêu vượt cấp; không trainer nào có dòng cho chiêu con phát sinh và 112 chưa học ở lv60; 9 phái khác và người chưa có phái ở lv60 không học chiêu đích.
- `listen::tests::baling_recruit_then_cai_bang_home_trainer_teaches_req_60_skills_at_lv60_and_survives_relog` (mới, giao thức): nhập Cái Bang qua NPC thật ở Ba Lăng, `talk` 何人我 của world 115 đã nạp: lv59 có 115–127, 129, 130 (chưa có 128), lv60 học đúng 128 với thông báo `Kháng Long Hữu Hối`; DB lưu đủ 115–130; logout + đăng nhập lại còn nguyên, nói lại không nhân đôi. Test giao thức mốc 30, 40, 50 giữ nguyên.
- Fail-trước: ba test trên rớt khi chạy với script chưa vá, xanh sau khi vá.

### Gate / phạm vi

`cargo test -q --workspace` chạy trực tiếp: exit 0, 0 failed (client 96, gameserver 196, còn lại 15, 7, 2, 1, 14, 10). `~/harness/gates/verify.sh .` chạy ở bước riêng trước commit. Commit **local-only, chưa push**.

## M-mgr2 — ngữ nghĩa duyệt và ô dữ liệu player trong mission

### Mô hình

- `Mission.players` là mảng slot: `data_index = vị trí + 1`, bắt đầu từ 1, không tái dùng trong cùng một mission instance. `DelMSPlayer`, logout và đổi nhân vật chỉ đặt `alive = false` (tombstone), `group` giữ nguyên. `CloseMission` xoá cả instance; mission tạo lại đánh số từ 1.
- `GetNextPlayer(mission, prev, group)`: `prev = 0` bắt đầu từ slot sống mới nhất; `prev` sống đi tiếp về slot sống cũ hơn (lọc `group` nếu khác 0); `prev` là tombstone hoặc chưa từng tồn tại trả `(0, 0)`. Giá trị kết thúc vẫn là `(0, 0)` như header kiểm (`if (idx == 0) then break`).
- `AddMSPlayer` luôn cấp slot mới. `DelMSPlayer` xoá một bản, là bản sống mới nhất của index. Logout xoá mọi bản sống của index trong mọi mission.

### Bốn điểm lệch đã đóng

Căn cứ trong `original-jxonline-minhphung/shared/`:

| Điểm verifier M-mgr | C++ gốc | Test |
|---|---|---|
| (a) Thứ tự duyệt | `Engine/Src/KLinkArray.cpp:55-58` chèn node mới ngay sau đầu; `Core/Src/KMission.h:342` `AddPlayer` chèn qua `m_UseIdx.Insert`; `KMission.h:193-217` `GetNextPlayer` đi theo `GetNext` | `mission_players_are_walked_from_the_newest_slot_to_the_oldest`, `mission_player_added_while_iterating_is_not_visited_by_the_running_loop` |
| (b) Xoá phần tử đang duyệt | `Engine/Src/KLinkArray.cpp:39` `Remove` đặt `nNext = 0`, nên `GetNext(idx)` ở `KMission.h:198` trả 0 | `mission_del_of_the_player_just_returned_stops_get_next_player`, `mission_player_removal_of_the_current_player_ends_the_iteration` |
| (c) `GetMSIdxGroup` ô đã xoá | `Core/Src/KMission.h:386-391` đọc `m_Data[idx]`, không kiểm ô còn dùng | `mission_idx_group_reads_the_old_group_of_a_deleted_slot` |
| (d) `AddMSPlayer` trùng | `Core/Src/KMission.h:320-346` lấy ô qua `FindFree`, không tìm trùng; `KMission.h:231-247` đếm theo bản ghi; `KMission.h:348-355` + `KMission.h:44-57` `RemovePlayer` xoá bản đầu tiên tìm thấy trong danh sách đang dùng (bản mới nhất) | `mission_add_same_player_twice_keeps_two_records_and_del_drops_the_newest` |

### Kỳ vọng test cũ đã đổi

- `mission_player_removal_keeps_data_indexes_stable_while_iterating` đổi tên thành `mission_player_removal_of_the_current_player_ends_the_iteration`; `123#0` → `3#2`: duyệt từ C, xoá C thì vòng dừng, A và B còn lại. Vì (a) và (b).
- `mission_timers_next_player_close_and_game_over_are_isolated`: `prev=0` `1:101` → `2:202`; `prev=1` `2:202` → `0:0`; `prev=2` `0:0` → `1:101`. Vì (a).
- `listen::tests::mission_players_added_over_protocol_resolve_by_player_index_and_leave_on_logout`: `MgrA/1 MgrB/2` → `MgrB/2 MgrA/1` và ba `next_player` tương ứng. Vì (a). Thêm khẳng định slot của B sau logout là tombstone còn group 2.
- `real_songjin_header_loads_and_drives_add_del_ms_player_and_game_over`: `1/1 2/2` → `2/2 1/1` vì (a); `SJ_JoinS` lần hai từ “no duplicate” `#2` → `1/1 2/2 1/1 #3` vì (d); sau đó cần hai lần `RemoveMSPlayer` mới hết A.
- Không đổi kỳ vọng nào khác.

### Còn lại

- Chưa đóng, giữ nguyên như đã khai ở M-mgr: `DelMSPlayer` không gọi `OnLeave`; `CloseMission` không chạy `EndMission` → `StopMission`; `GameOver` theo từng người chơi (camp, hồi sinh, warp vẫn rơi vào caller).
- `Msg2MSAll` gửi một lần cho mỗi player còn sống; gốc (`KMission.h:169-184`) gửi theo bản ghi nên player có hai bản nhận hai lần. Giữ một lần theo yêu cầu lát này.
- Gốc trả ô đã xoá về free list và cấp lại (`KLinkArrayTemplate.h:57`), nên ô cũ có thể bị player sau ghi đè; Rust không tái dùng slot. Hệ quả: tombstone tích luỹ tới khi mission bị đóng, và không có trần `MAX_PLAYER` cho số bản ghi.

Commit local-only, chưa push.

## M-combat5 — quái cast kỹ năng nguyên tố/độc lên người chơi

Đóng điểm "Chưa áp dụng" của M-combat4: kháng băng/lửa/lôi/độc của người chơi nay có điểm áp. Phạm vi: template quái có chiêu nguyên tố hoặc độc trong `NpcS.txt`; template khác không đổi.

### Ngữ nghĩa gốc đã chốt (trước khi code)

Trích `original-jxonline-minhphung/server/LINUX/Core/` (số dòng C++ theo file đã chuyển GBK → UTF-8).

| Điểm | Gốc | Vị trí |
|---|---|---|
| Chiêu của quái | `Skill1..4` là **tên** chiêu (tra `SkillName` trong `Skills.txt`, dòng khớp đầu tiên), `Level1..4` là tham số `b\|k` qua `GetNpcLevelData` = `floor(k·npcLevel + b)`; cấp 0 ⇒ slot trống. Cấp chiêu tối đa 64 (`MAX_SKILLLEVEL`), không kẹp theo `MaxLevel` | `KNpcTemplate.cpp` `InitNpcLevelData`, `SkillString2Id`; `KSkillList.cpp::SetNpcSkill`; `KSkillManager.h::GetSkill` |
| Chọn chiêu | `AIMode` 1/4: `g_Random(100)` so luỹ tiến với `AIParam2..5` cho slot 1..4. `AIMode` 2/3/5/6: so với `AIParam5..7` cho slot 2..4 (slot 1 dành cho nhánh máu thấp). Phần dư: đứng chờ | `KNpcAI.cpp::ProcessAIType01..06` |
| Ngoài tầm mọi chiêu | khoảng cách > `AttackRadius` lớn nhất trong 4 slot ⇒ không chọn chiêu, tiến lại | `KNpc.cpp::LoadDataFromTemplate` (`m_AiParam[MAX_AI_PARAM-1]`), `KNpcAI.cpp` |
| Điều kiện cast | `distance <= AttackRadius` của chiêu đã chọn **và** `VisionRadius > distance`; không thì đi tới | `KNpcAI.cpp::FollowAttack`, `InEyeshot` |
| Nhịp | AI chạy mỗi `AIMaxTime` = 25 frame (`NpcS.txt` không có cột này, mặc định 25); hành động dài `CastSpeed` frame (`AttackSpeed` nếu `IsPhysical`), cả hai = 25; `TimePerCast` (0 hoặc 2) là cooldown riêng của chiêu. Hiệu dụng `max(25, frame hành động, TimePerCast)` = **25 frame** | `KNpcAI.cpp::Activate`, `KNpc.cpp::DoOrdinSkill`, `OnSkill`, `KSkillList.cpp::CanCast` |
| Mana | quái không trả mana (`m_Kind != kind_player \|\| Cost(...)`) | `KNpc.cpp::DoSkill` |
| Trúng/trượt | chỉ roll `CheckHitTarget(AR quái, phòng thủ người chơi)` khi `IsUseAR = 1` (238, 242); 88, 200, 233, 236, 239, 240 luôn trúng | `KMissle.cpp::ProcessDamage`, `KNpc.cpp::ReceiveDamage` |
| Packet | cùng `AppendSkillEffect` với người chơi: `physicsenhance_p` scale `min_dmg..max_dmg` của quái, các `*damage_v` lấy từ `GetSkillLevelData` của chính script chiêu; quái không có damage hệ cộng thêm (`RestoreNpcBaseInfo` memset 0) | `KNpc.cpp::AppendSkillEffect` |
| Kháng | người chơi là `KNpc`, cùng `CalcDamage`: từng packet qua kháng hệ tương ứng, `d·(100−res)/100` | `KNpc.cpp::CalcDamage` |
| Độc lên người chơi | cùng `ReceiveDamage`/`ProcessState` với quái: packet gây ngay `nValue[0]`, thời lượng `nValue[1]`, chu kỳ `nValue[2]`, trúng lại trộn như M-combat2, **mỗi tick qua kháng độc của người chơi** | `KNpc.cpp::ReceiveDamage`, `ProcessState` |
| Chết / hồi sinh | hồi sinh gọi `ClearNormalState`, xoá `m_PoisonState` | `KNpc.cpp::ClearNormalState` |

### Nguồn dữ liệu

Kiểm kê spawn thật của các world đang nạp: **20 template, 1524 instance** kind 0 có chiêu nguyên tố/độc chọn được.

| Template `NpcS` | Chiêu | Tầm | Packet (script trong `data/server/script/skill/`) | AR |
|---|---|---:|---|---|
| 20–23 (các loại 蟒蛇) | 200 吐毒水 | 180 | độc `(2+lv, 300, 10)` — `special/毒攻击.lua` | không |
| 149, 161, 163, 164 | 233 残阳如血npc | 270 | lửa `1+8lv .. 11+15lv` — `npc/残阳如血.lua` | không |
| 141, 142 | 240 霹雳弹npc | 320 | lửa `1+6lv .. 10+16lv` — `npc/霹雳弹.lua` | không |
| 157, 158, 166, 168 | 242 斩龙诀npc | 72 | vật lý `+(5+2lv)%` và lửa `6+3lv` — `npc/斩龙决.lua` | có |
| 159, 160 | 238 惊雷斩npc | 72 | vật lý `+(5+2lv)%` và lôi `7+6lv` — `npc/惊雷斩.lua` | có |
| 146 | 239 怒雷指npc | 400 | lôi `8lv .. 10+15lv` — `npc/怒雷指.lua` | không |
| 155, 156 | 236 风花雪月npc | 360 | băng `10+8lv .. 40+20lv` — `npc/风云突起.lua` | không |
| 412 战斗尼姑 | 88 不灭不绝 | 360 | vật lý `+(75+floor(8.5lv))%` và băng `10+lv` — `emei/不灭不绝.lua` | không |

Không có danh sách template/skill id trong code: điều kiện là dữ liệu (`SkillStyle 0`, `BaseSkill 1`, một missile, `MisslesForm 1`, không event, có `colddamage_v`/`firedamage_v`/`lightingdamage_v`/`poisondamage_v`) và slot đó có xác suất > 0. `deadlystrike_p` của 88 không vào damage (gốc chỉ cộng vào `m_CurrentDeadlyStrike`, không nơi nào đọc).

### Triển khai

- `combat.rs::load_npc_skills` tiền tính `GetSkillLevelData` cấp 1..64 cho chiêu quái, dùng chung `eval_skill_level_script` + `build_skill_effects` với chiêu người chơi. `NpcTemplateTable::caster` giải slot theo cấp quái lúc dựng NPC (cả `build_npcs` và `build_dynamic_npc`) vào `NpcInstance.cast_ai`; quái không có chiêu loại này có `cast_ai = None` và đi đúng nhánh cũ.
- `combat.rs::tick_npcs`: quái có `cast_ai` roll slot mỗi 25 frame (RNG tất định theo frame + id). Slot chiêu ⇒ `skill_formula_damage(effect, min_dmg, max_dmg, kháng người chơi, seed)`; slot vật lý ⇒ đòn đánh thường sẵn có (tầm 112, 22 frame); slot trống ⇒ đứng.
- Điểm áp kháng: `combat.rs::player_resist` (năm hệ từ `resistances()`), dùng cho packet lúc trúng và cho từng tick độc.
- Đòn thường và đòn chiêu dùng chung `combat.rs::hit_role` (trừ HP, `phit`, `stat_dirty`, chết) và `revive_role` (rev_pos, `save_pending`, xoá độc) tách ra từ nhánh cũ.
- `Role.poison: Option<PlayerPoison>`, chỉ runtime; tick ở đầu `tick_npcs` bằng cùng quy tắc `(expires_at - now) % chu_kỳ == 0` với độc trên quái. Chết do độc đi qua `revive_role`, không rơi đồ.
- Client không sửa, format dòng không đổi: chiêu và tick độc dùng `phit <npc_id> <damage>`, trượt dùng `pmiss <npc_id>`.

### Test chứng minh (số tính tay)

Nhân vật mẫu: Mộc cấp 20 trần trụi, kháng (vật lý, băng, lôi, lửa, độc) = (−3, 0, 5, 0, 0).

- `combat::tests::monster_skill_slots_radius_period_and_formulas_come_from_real_data`: 山贼01 (163) cấp 20 ⇒ 233 cấp `floor(1+0.2·20)` = 5, lửa 41..86, tầm 270, nhịp 25, roll 0..59 cast / 60..99 chờ. Thêm 20 lv15 (độc 3/300/10), 158 lv40 (242 cấp 9: +23%, lửa 33), 146 lv30 (239 cấp 7: lôi 56..115), 155 lv90 (236 cấp 19: băng 162..420), 412 lv20 (88 cấp 4: +109%, băng 14), 149 (slot trộn vật lý/lửa).
- `combat::tests::only_templates_with_elemental_or_poison_slots_get_a_cast_ai`: đủ 20 template trên có `cast_ai`; 东北虎/白虎/金钱豹/狐狸/蜘蛛/练功木桩 không có.
- `listen::tests::monster_fire_skill_is_reduced_by_player_fire_resistance_over_protocol`: 8 frame, `r ∈ [41,86)`: kháng lửa 0 mất `r`; `equip` đai dòng 102 = 20 mất `r·80/100`.
- `listen::tests::monster_light_and_mixed_skills_use_each_player_resistance_over_protocol`: 239 lên kháng lôi +5 mất `r·95/100`, `r ∈ [56,115)`; 242 lv9 với quái 200..400 mất `p·103/100 + 33` (vật lý kháng −3, `p` roll trên 246..492; lửa kháng 0); AR 0 ⇒ `pmiss`, mất 0.
- `listen::tests::monster_does_not_cast_out_of_range_when_idle_or_on_cooldown_over_protocol`: 233 ở khoảng cách 271 không cast, 270 cast; roll ≥ 60 không cast; sau một lần cast, +1..+24 không mất máu, +25 cast lại; `phit` có trong reply `npcs`.
- `listen::tests::monster_poison_ticks_on_player_merges_resists_and_expires_over_protocol`: 200 lv1 mất 3 lúc trúng rồi 3 tại +10,+20,…,+300 và dừng tới +400; trúng lại ở +55 (còn 245) ⇒ 6/tick, chu kỳ 10, còn 272: tick tại +2,+12,…,+272; đai dòng 101 = 40 ⇒ `3·60/100` = 1 lúc trúng và 1 mỗi tick.
- `listen::tests::monster_poison_death_revives_player_like_a_hit_death_over_protocol`: còn 3 máu, tick +10 ⇒ warp hồi sinh, đầy máu, `fight_state` 0, hết độc, `save_pending`, không có đồ rơi.
- Hồi quy: không sửa kỳ vọng nào của test cũ (chỉ thêm `poison: None` / `cast_ai: None` vào các struct literal trong test).

### Chưa làm và lý do

- **Nhánh máu thấp** của `AIMode` 2/3/5/6 (tự hồi máu bằng 101 治疗术, bỏ chạy, AI3 dùng slot 1): engine chưa có NPC tự buff và chưa có flee. Quái máu thấp vẫn chọn chiêu như nhánh thường.
- **Tuần tra/chờ theo xác suất khi ngoài tầm** (`AIParam` 6..9), `ActiveRadius`, tự tìm địch của AI chủ động: giữ aggro và leash 550 hiện có của engine.
- **Missile**: damage áp ngay ở frame cast lên đúng mục tiêu aggro; chưa mô phỏng `WaitTime`, frame ra đòn, đường bay, né bằng di chuyển, `CollidRange`/AoE.
- **Chiêu nhiều missile hoặc form khác** (50 của 战场宋弓兵, 102 của 雪怪): cần mô phỏng số viên trúng, không bật. Các template này không spawn tĩnh trong world đang nạp; 234, 237, 241, 85 cũng không có spawn tĩnh (234/237/241/85 qua cùng bộ lọc nên sẽ cast nếu script `AddNpc`).
- **Chiêu vật lý tầm xa không nguyên tố** (196, 197, 198, 235…): ngoài phạm vi, giữ đòn thường.
- Đóng băng (`colddamage_v.nValue[1]` của các chiêu trên đều 0), `PoisonTimeReducePercent`, giáp hệ, mana shield, phản damage.
- Độc trên người chơi không lưu DB: thoát ra vào lại là hết.

Commit local-only, chưa push.

## M-combat5-fix — nhịp AI, KeepAttackRange, slot rỗng của quái có chiêu

Đóng 4 MINOR của verifier M-combat5. Chỉ áp cho quái có `cast_ai`; quái không có `cast_ai` giữ nguyên đường cũ (tầm 112, +22 frame).

### Cơ chế mốc AI đã chốt

Trích `original-jxonline-minhphung/server/LINUX/Core/`:

- Mốc là mốc **riêng từng NPC**, không phải pha chung server và không tính từ spawn frame: `KNpc.cpp:215` khởi tạo `m_NextAITime = 0`; `KNpcAI.cpp:40-42` `if (m_NextAITime <= nCurTime) { m_NextAITime = nCurTime + m_AIMAXTime; switch (m_AiMode) ... }`; `m_AIMAXTime` = 25 (`KNpc.cpp:214`, `KNpcTemplate.cpp:140`).
- Mốc chạy cả khi chưa có địch (nhánh tuần tra nằm trong cùng `ProcessAIType0x`), và trượt tới frame đầu tiên có `m_ProcessAI = 1` nếu NPC đang ra chiêu / bị đánh / chết (`KNpc.cpp:407-410`, `:1799`, `:1935`).
- `do_skill` chỉ phát từ `FollowAttack` (`KNpcAI.cpp:1019-1045`), tức chỉ tại mốc. Nếu lúc mốc còn ngoài tầm thì lệnh là `do_walk`; vào tầm giữa cửa sổ vẫn phải đợi mốc sau. Đòn thường của quái cũng là một `Skill` trong slot nên cùng nhịp 25.
- `KeepAttackRange` (`KNpcAI.cpp:1005-1017`) gọi từ đúng một chỗ: đầu `FollowAttack`, `if (distance <= 32) { KeepAttackRange(i, 32); return; }` (`:1028-1032`), chung cho AI 01–06; `distance` là `(int)sqrt`.
- Roll trúng slot mà `SetActiveSkill` trả FALSE (không có skill id hoặc cấp 0, `KNpc.cpp:3194`) ⇒ `CommonAction()`. Phần dư của roll (ngoài mọi `AIParam`) là `return` = chờ, không phải `CommonAction`.

Trong Rust mốc lưu ở trường runtime sẵn có `NpcCastAi.next_ai_tick` (không persist); trường `planned` cũ thay bằng `plan` (đứng / đuổi / đi tới `patrol_target`) cho các frame giữa hai mốc.

### Đã đóng

1. **Cast giữa cửa sổ**: `combat.rs::NpcCastAi::step` chỉ roll và chỉ trả `Cast`/`Physical` khi `now >= next_ai_tick`, kể cả khi ngoài `max_radius`; giữa hai mốc chỉ đứng hoặc đi. Quái chưa aggro vẫn đẩy mốc mỗi 25 frame.
2. **+22 → +25**: nhánh đòn thường trong `combat.rs::tick_npcs` dùng `NPC_AI_PERIOD` khi có `cast_ai`.
3. **KeepAttackRange**: quái có ít nhất một slot cast xác suất > 0 với `AttackRadius` > 112 (`NpcCaster.ranged`), tại mốc có `(int)dist <= 32` và roll ra chiêu hoặc đòn thường ⇒ đi lùi qua `keep_range_point` + `step_toward` (không `allow_unblock`), không gây damage. Điểm lùi bị chắn ⇒ đứng. 157/158/159/160/166/168 (chỉ có 238/242 tầm 72) không áp.
4. **Slot rỗng**: `NpcSlot::Empty` tách khỏi `Idle`; roll trúng ⇒ `wander_point` (±128 quanh vị trí hiện tại, ô đi được, ngoài safe zone, seed `now`/id như patrol sẵn có). **Cả 20 template đang cast đều không có slot rỗng với xác suất > 0**, nên nhánh này chỉ khớp cơ chế, hôm nay không quan sát được.

### Test

- `caster_entering_range_mid_window_waits_for_the_next_ai_mark`: 233 (tầm 270), bắt đầu ở 300, vào tầm ở +5, không sự kiện nào tới +24, cast đúng +25.
- `idle_caster_keeps_its_ai_phase_until_it_gets_a_target`: mốc chạy lúc chưa aggro, aggro ở +1 vẫn cast ở +25.
- `caster_physical_slot_repeats_every_25_frames_and_plain_melee_keeps_22`: 149 đánh ở +0, không đánh ở +22, đánh ở +25; vào tầm 112 giữa cửa sổ cũng đợi +25; quái không `cast_ai` vẫn +22.
- `ranged_caster_steps_back_when_too_close_instead_of_attacking`: dist 0/20/32 lùi về 34 không damage, cast ở +25; dist 33 cast ngay tại mốc; bị chắn thì đứng yên.
- `melee_only_caster_does_not_keep_attack_range`: cờ `ranged` của đủ 20 template, và 158 ở dist 20 vẫn ra đòn.
- `rolled_empty_slot_wanders_to_a_walkable_point_near_the_monster`: template 163 thật với slot 3 xoá trong bộ nhớ và gán 40%.
- Hồi quy: kỳ vọng cũ duy nhất phải sửa nằm trong `monster_skill_slots_radius_period_and_formulas_come_from_real_data` (hai lần gọi `step` ngoài/trong tầm trước đây dùng chung một `ai` ở cùng frame; nay lần gọi giữa hai mốc trả kế hoạch của mốc trước). Không sửa test nào trong `listen.rs`.

### Lệch còn lại đã biết

- Backlog giữ nguyên: nhánh máu thấp (tự hồi máu / bỏ chạy), tuần tra/chờ theo `AIParam` khi ngoài tầm (hiện luôn tiến lại), missile và né.
- Gốc lùi tới đúng 32, mà 32 lại thoả `distance <= 32` nên có thể kẹt không bao giờ đánh; Rust lùi tới 34.
- Gốc áp `KeepAttackRange` và nhịp 25 cho mọi quái AI 01–06, kể cả cận chiến; Rust chỉ áp lùi cho quái có chiêu tầm xa và giữ +22 cho quái không có `cast_ai`.
- `CommonAction` gốc đi quanh `m_Origin` (80% về đúng điểm gốc, 20% lệch `g_Random(ActiveRadius/2)`); Rust lang thang quanh vị trí hiện tại.

Commit local-only, chưa push.

## M-mgr3 — `CloseMission`/`EndMission`, `OnLeave`, tác động theo `PlayerIndex`

### Ngữ nghĩa gốc đã chốt (trước khi code)

Trích `original-jxonline-minhphung/shared/Core/Src/`; thân hàm Lua từ `data/server/宋金战场头文件.lua` (`GameOver`) và `data/server/script/missions/宋金战场pk战/宋金战场pk大战.lua` (`EndMission`, `OnLeave`; header không định nghĩa hai hàm này). `GameOver` đã port khớp server1 từng dòng trừ `SetCreateTeam`, `SetDeathScript`, `SetPunish`, `SetPKFlag` đã cắt ở M-mgr vì engine chưa có. **Cập nhật M-songjin4:** `SetDeathScript` đã khôi phục/cài; `SetCreateTeam`/`SetPunish`/`SetPKFlag` vẫn backlog.

| Hàm | Gọi từ | Đích theo gốc | Vị trí C++ | Rust trước lát | Commit/rollback ở Rust sau lát |
|---|---|---|---|---|---|
| `GetNextPlayer`, `GetMSIdxGroup` | `GameOver` | mission của subworld, không theo player | `ScriptFuns.cpp` `LuaGetNextPlayer` | mission | không đổi |
| `SetMissionV` ×6, `StopMissionTimer` ×2 | `EndMission` | mission của subworld | `LuaStopMissionTimer` | mission | ghi ngay, không rollback (như cũ) |
| `Msg2MSAll` | `OnLeave` | mission | `KMission.h` `Msg2All` | mission | không đổi |
| `GetName` | `OnLeave` | `PlayerIndex` | `ScriptFuns.cpp:2804` | đã theo đích (M-mgr) | chỉ đọc |
| `SetLogoutRV` | `GameOver`, `OnLeave` | `PlayerIndex` | `ScriptFuns.cpp:4494` | đã theo đích (M-mgr) | từng người, cuối lượt |
| `GetCamp` | `GameOver` | `PlayerIndex` | `ScriptFuns.cpp:2174`, macro `:2162` | caller | chỉ đọc |
| `SetCurCamp` | `GameOver` | `PlayerIndex` | `ScriptFuns.cpp:2192` | caller | từng người, cuối lượt |
| `SetTaskTemp` | `GameOver` | `PlayerIndex` (đọc thẳng global) | `ScriptFuns.cpp:1037` | caller | từng người, cuối lượt |
| `SetRevPos` | `GameOver` | `PlayerIndex`; dạng 1 tham số lấy world của player đích | `ScriptFuns.cpp:2120`, `KPlayer.cpp:982` | caller | từng người, cuối lượt |
| `SetFightState` | `GameOver` (và `RunMission`) | `PlayerIndex` | `ScriptFuns.cpp:3252` | caller | từng người, cuối lượt |
| `NewWorld` | `GameOver` | `PlayerIndex`; `ChangeWorld` trên NPC của player đích | `ScriptFuns.cpp:1334` | caller | từng người, cuối lượt; warp tới session của đích |

Gốc không có rollback: mỗi lời gọi có hiệu lực ngay. Rust giữ luật cũ cho caller (view của caller commit cả lượt, lượt lỗi thì bỏ) và commit phần của từng người chơi khác khi lượt chạy kết thúc, kể cả khi lượt đó lỗi.

Lifecycle:

- `LuaCloseMission` (`ScriptFuns.cpp:3945-3968`): chỉ khi mission tồn tại; file script lấy từ `settings/task/missions.txt` dòng `id + 1`, cột 2 (mission object **không** lưu tên file; repo: mission 1 → `宋金战场pk大战.lua`); chạy `EndMission(0)` rồi `StopMission` rồi `Remove`.
- Lỗi Lua trong `EndMission`: `KMission::ExecuteScript` (`KMission.cpp`) bỏ qua giá trị trả về của `CallFunction`, `LuaCloseMission` không kiểm gì, nên gốc **vẫn đóng**.
- `KMission::RemovePlayer` (`KMission.h:348-367`): gỡ bản ghi **trước**; chỉ khi gỡ được và mission id khác 0 mới chạy `OnLeave(PlayerIndex bị gỡ)`, cùng bảng `missions.txt`.
- `KMission::ExecuteScript` chạy trong Lua state của file mission và không gán `PlayerIndex`; `PlayerIndex = pidx` trong `EndMission` không rò về script gọi `CloseMission`.

### Thiết kế per-target đã chọn

- Danh sách theo đích: `GetName`, `SetLogoutRV`, `GetCamp`, `SetCurCamp`, `SetTaskTemp`, `SetRevPos`, `SetFightState`, `NewWorld`. Hàm khác (`SetPos`, `SetTask`, `GetTaskTemp`, `Msg2Player`, `Earn`, `AddItem`…) giữ nguyên, tác động lên caller.
- Đích được giải tại thời điểm gọi từ global `PlayerIndex` (`lua_vm.rs::script_target`): index của caller → view caller; index của role online khác → role đó; slot đã trả → không ai; không có / chưa từng cấp → caller ở lượt chạy thường (hành vi cũ), không ai trong `EndMission`/`OnLeave`.
- Không clone cả nhân vật đích. Trước lượt chạy `listen.rs::refresh_target_views` chụp từ `accounts` qua directory đúng hai trường cần đọc (`world`, `camp`); mỗi lời ghi thành một `TargetWrite` (account + character_id + một trường) trong `MissionState`.
- Sau lượt chạy `listen.rs::apply_target_writes` áp theo thứ tự ghi lên role khớp cả account lẫn character_id, lưu DB khi đổi `world`/toạ độ/`cur_camp`/`rev_pos` (lưu hỏng thì `save_pending`). Ba đường vào đều áp: script của role, timer của role, timer mission.
- Warp của đích đi qua `playable_position` và `Role.pending_warp` sẵn có; client của đích nhận dòng `warp` ở lệnh kế tiếp có `flush_pending` (`move`, `jump`, `npcs`, `attack`, `chat`). Độ trễ chấp nhận: tối đa một nhịp poll của client đích.
- Đánh đổi: ghi từng trường thay vì commit nguyên view nên không đè máu, túi đồ, task… của đích; đổi lại trong cùng một lượt không đọc lại được giá trị vừa ghi cho đích (trừ `world` sau `NewWorld`). Nếu đích đang có lượt script riêng chạy dở từ snapshot cũ, snapshot đó vẫn có thể đè (cùng giới hạn đã khai ở M-mgr).

### Lifecycle

- `CloseMission(id)`: mission tồn tại → chạy `EndMission` của script theo `missions.txt` trong Lua state riêng, chung `ScriptCtx` → xoá mission (timers, players, values). `CloseMission(id)` gọi lại từ trong chính `EndMission` là no-op.
- Lỗi Lua trong `EndMission`: **vẫn đóng trọn mission** theo C++, log qua `eprintln!`, script gọi chạy tiếp; phần đã làm trước lỗi giữ nguyên. Không xác định được script (không có dòng trong `missions.txt` hoặc không đọc được file): log và vẫn đóng như trước lát này.
- `DelMSPlayer`: tombstone bản ghi trước, chỉ khi gỡ được và id khác 0 mới chạy `OnLeave(index)` với `PlayerIndex = index`. Lồng nhau chặn ở 8 tầng.
- Hook Rust `GameOver` giữ nguyên vai trò fallback khi không có header. Header và script gốc không sửa.

### Test

- (a) `lua_vm::tests::close_mission_runs_end_mission_before_stopping_the_mission`: `EndMission` còn thấy value 5, 1 player, timer 50; sau đó tất cả về 0 kể cả value nó vừa ghi; mission khác nguyên vẹn. Lỗi Lua: `lua_vm::tests::lua_error_in_end_mission_still_closes_the_whole_mission`.
- (b) `lua_vm::tests::del_ms_player_runs_on_leave_as_the_removed_player`: `OnLeave` thấy `PlayerIndex = 2`, tên Beta, count đã giảm; task temp và fight state vào B, caller không đổi; xoá người không còn trong mission và mission id 0 không gọi `OnLeave`.
- (c) `lua_vm::tests::real_close_mission_game_over_applies_header_reset_to_each_player_once`: script, header và `missions.txt` thật; caller phe Tống nhận nhánh Tống vào view của mình, B phe Kim nhận đúng 5 lời ghi nhánh Kim + `logout_rv`, không lời ghi nào cho caller.
- (c) end-to-end `listen::tests::songjin_close_mission_resets_and_warps_each_online_player_from_every_script_entry`: hai role online hai phe, lần lượt qua timer mission, script của role, timer của role (world 44 được nạp giả trong test); kiểm camp, điểm hồi sinh, task temp, `logout_rv`, fight state, vị trí, DB, dòng `warp` tới session của B đúng một lần; role thứ ba ngoài mission không đổi.
- `lua_vm::tests::player_index_target_writes_survive_a_failing_run_and_skip_released_slots`.
- (d) Toàn bộ test mission/M-mgr/M-mgr2 cũ xanh nguyên văn, **không đổi kỳ vọng nào**.

### Chưa đóng

- **World 44 không có trong `data/server/maps/WorldSet.ini`.** Trên server hiện tại `NewWorld(44, …)` của `GameOver` chỉ gửi “Bản đồ 44 chưa được tải” cho từng người; camp, hồi sinh, fight state vẫn áp. Nạp map chiến trường/map đích và mở mission từ map thật thuộc lát sau.
- **Cảnh báo cho lát “đổi world tự rời mission”:** gốc `KNpc::ChangeWorld` gọi `m_MissionArray.RemovePlayer` khi sang world khác, và `GetNextPlayer(idx vừa gỡ)` trả 0 (M-mgr2). Ghép hai điều đó, `GameOver` của header ở gốc dừng sau người đầu tiên được `NewWorld`. Rust chưa rời mission khi đổi world nên đang xử lý đủ mọi người; nếu port nguyên `ChangeWorld` thì phải quyết cách xử lý vòng lặp này trước.
- Logout và đổi nhân vật tombstone bản ghi nhưng chưa gọi `OnLeave` (gốc gọi ở `KPlayerSet` qua cùng `RemovePlayer`).
- `InitMission`/`RunMission` dạng hàm engine (`ScriptFuns.cpp:3900-3943`) chưa đăng ký.
- `Msg2MSAll` vẫn phát sau lượt chạy, nên tin gửi ngay trước `CloseMission` trong cùng lượt không có người nhận (hành vi có từ trước lát này).

### Gate / phạm vi

`cargo test -q --workspace` chạy trực tiếp: 0 failed (client 96, gameserver 220, còn lại 15, 7, 2, 1, 14, 10). `~/harness/gates/verify.sh .` chạy ở bước riêng trước commit. `git fetch origin` trả `Repository not found`; rebase-guard trên ref local: 0 behind. Commit **local-only, chưa push**.

## M-mgr3-fix — đóng 3 MINOR của M-mgr3

- **Race ghi đè world khi warp người đích** (`listen.rs`): gom phần áp snapshot script vào `.stats`/vị trí thành `apply_role_snapshot`; khi `role.pending_warp.is_some()` và `outcome.warped.is_none()` thì giữ nguyên `world/x/y` đang là đích warp thay vì ghi đè bằng snapshot cũ. Dùng cho cả 4 điểm commit script (`talk`, `obj`, `choose`, trap trong `move`); đường có `outcome.warped` vẫn ghi đè như cũ.
- **`SetFightState` chuẩn hoá bool** (`lua_vm.rs::cb_set_fight_state`): lưu `0/1` theo `Lua_ValueToNumber(L,1) != 0` của gốc (`ScriptFuns.cpp:3252` `LuaSetFightState`); nil/không đối số vẫn thành `0` như trước (Lua `tointegerx` mặc định 0).
- **`SetCurCamp` nhánh caller chặn âm** (`lua_vm.rs::cb_set_cur_camp`): thêm `if value >= 0` cho `ScriptTarget::Caller`, khớp `if (nValue < 0) return 0;` của gốc (`ScriptFuns.cpp:2192` `LuaSetPlayerCurrentCamp`) và nhánh đích đã có.

### Test

- Race (mức hàm commit): `listen::tests::pending_warp_is_not_overwritten_by_a_stale_role_script_snapshot` — role có `pending_warp`, snapshot cũ ghi world cũ; `apply_role_snapshot` giữ world/x/y đích, DB lưu đúng, `flush_pending` phát `warp` đích đúng một lần; `outcome.warped` vẫn thắng snapshot.
- `lua_vm::tests::set_fight_state_normalizes_to_bool_and_set_cur_camp_rejects_negative_caller`: `SetFightState(2) -> 1`, `(0) -> 0`, `(-3) -> 1` (cả caller lẫn target write); `SetCurCamp(-1)` không đổi camp ở cả caller lẫn nhánh đích, `SetCurCamp(3)` vẫn ghi.

Commit local-only, chưa push.

## M-mgr3-fix2 — đóng 2 MINOR còn lại của M-mgr3

- **Warp cũ phát lại sau khi script tự warp** (`listen.rs::apply_role_snapshot`): nhánh `outcome.warped.is_some()` xoá thêm `role.pending_warp = None`; trước đây `pending_warp` cũ (ví dụ đích từ tick mission tới world 44) còn treo, `flush_pending` sau đó phát `warp 44 …` cũ dù server/DB đã ở vị trí script. Nhánh `pending_warp.is_some() && warped.is_none()` giữ nguyên hành vi M-mgr3-fix.
- **`SetFightState` đọc số thực** (`lua_vm.rs::cb_set_fight_state`): đổi `tointegerx` sang `lua_tonumberx != 0.0`, khớp `Lua_ValueToNumber(L,1) != 0` (`lua_tonumber` của gốc, `ScriptFuns.cpp:3252`); `SetFightState(0.5)`/`(-0.5)` → 1; `2/0/-3` giữ nguyên; `nil`/không đối số vẫn thành 0.

### Test

- `listen::tests::pending_warp_is_not_overwritten_by_a_stale_role_script_snapshot`: thêm ca role đang có `pending_warp = Some((44,10,20))`, áp snapshot với `outcome.warped = Some((53,50432,100864))` → vị trí theo script, `pending_warp == None`, `flush_pending` sau đó không phát dòng `warp` cũ.
- `lua_vm::tests::set_fight_state_normalizes_to_bool_and_set_cur_camp_rejects_negative_caller`: thêm `SetFightState(0.5) -> 1`, `SetFightState(-0.5) -> 1`, `SetFightState(nil) -> 0`, `SetFightState() -> 0`; các ca `2/0/-3` và `SetCurCamp` giữ nguyên xanh.

Commit local-only, chưa push.

## T2-cities — smoke hội thoại NPC ở các thành và trấn đã nạp

### Phạm vi

`WorldSet.ini` hiện có **60 slot**, 56 slot có `.wor`, 55 map có thư mục region. Tập world của lát này là 8 thành/thị trấn/thôn đã nạp và có NPC thoại: **1** Phượng Tường, **20** Giang Tân, **37** Biện Kinh, **54** Nam Nhạc, **55** Đào Hoa Nguyên, **78** Tương Dương, **80** Dương Châu, **101** Đạo Hương. Không tính: 53 Ba Lăng, 25 Đường Môn, 11 Thành Đô (loại theo phạm vi giao), map nhà môn phái và map con trainer, Hành Sơn phái (56/57/58), đảo/hang/mê cung/mật đạo (68, 69, 79, 91…), và 100 Chu Tiên trấn (không có thư mục region nên không có NPC).

NPC talker = `NpcInstance` do `combat::build_npcs` dựng từ `load_map`, `kind == 3`, có script path (đúng điều kiện của lệnh `talk`).

### Kiểm kê trước / sau

Chạy `main()` từng script distinct qua `run_script` trên `data/server`, nhân vật mặc định như M-obj4. Trước = HEAD `609fad6ac`, trước mọi thay đổi.

| World | Distinct script | OK trước | File thiếu | Include file con thiếu | OK sau | Lỗi sau |
|---|---:|---:|---:|---:|---:|---:|
| 1 Phượng Tường | 56 | 0 | 56 | 0 | 54 | 2 |
| 20 Giang Tân | 23 | 21 | 0 | 2 | 23 | 0 |
| 37 Biện Kinh | 61 | 0 | 61 | 0 | 59 | 2 |
| 54 Nam Nhạc | 15 | 15 | 0 | 0 | 15 | 0 |
| 55 Đào Hoa Nguyên | 7 | 7 | 0 | 0 | 7 | 0 |
| 78 Tương Dương | 57 | 57 | 0 | 0 | 57 | 0 |
| 80 Dương Châu | 60 | 60 | 0 | 0 | 60 | 0 |
| 101 Đạo Hương | 36 | 0 | 36 | 0 | 34 | 2 |
| **Hợp (bỏ trùng giữa các world)** | **308** | **160** | **146** | **2** | **306** | **2** |

Cột “sau” là trạng thái sau T2-cities-fix. 2 script lỗi ở cả ba world 1/37/101 là cùng hai file chưa port: `script/global/seasonnpc.lua` (Dã Tẩu) và `script/global/路人_礼官.lua` (Lễ Quan).

Cả 146 file thiếu đều có ở server1 cùng đường dẫn. Chạy thử bản chuyển mã thô (chưa cắt gì) cho thấy lớp lỗi thứ hai nằm sau "file thiếu": helper của Include chưa có (`tiejiang_city`, `store_sel_extend`, `default_talk`, `CityStationCommon`, `gsoldier_entance`, `learn`…), hook sự kiện (`allbrother_0801_*`, `nt_*`, nhánh nhiệm vụ mới), hàm engine chưa đăng ký (`GetByte`, `SetByte`, `AddNote`, `GetItemCount`) và hàm chỉ có ở engine server1 (`GetLocalDate`, `IncludeLib`). Đã xử lý theo bảng dưới, trừ hai script Dã Tẩu và Lễ Quan (xem T2-cities-fix).

### File đã thêm (158 file sau T2-cities-fix, UTF-8 + BOM, CRLF)

- **144 trong 146 script NPC** thiếu của world 1/37/101, đúng đường dẫn trong `Region_S`. Giải mã theo từng đoạn như M-obj3 (comment GB18030 nếu strict decode được, literal TCVN3 → Unicode; byte `0x85/0x93/0x94` theo cp1252 `…“”`); bỏ marker `<#>` của server1.
- **4 file con Include** của Giang Tân: `tmnpc13/tmnpc13_default.lua`, `tmnpc13/tmnpc13_utask_54.lua`, `tmnpc14/tmnpc14_default.lua`, `tmnpc14/tmnpc14_utask_54.lua` (nguyên từ server1; hai script cha trong repo không sửa).
- **10 helper `script/global/`** viết gọn từ file server1 cùng đường dẫn, chỉ giữ phần thoại chạy được: `global_tiejiang.lua`, `global_zahuodian.lua`, `map_helper.lua`, `dicegame.lua`, `路人_衙门卫兵.lua`, `零贩功能.lua`, `钱庄功能.lua`, `送信任务.lua`, `洗pk的衙役.lua`, `各派接引弟子/轻功_武师模板.lua`. Trước lát này không script nào trong repo tham chiếu 10 file này.

File Lua trong repo: 957 → **1115**. Không sửa `Region_S`, `NpcS`, settings, map, và không sửa script nào đã có sẵn.

### Từng chỗ cắt / adapt

| Script | Cắt hoặc đổi | Giữ lại |
|---|---|---|
| `global_tiejiang.lua` (4 thợ rèn) | `DailogClass`, activity/EventSys, cửa hàng tinh lực, đúc, khảm nạm, đồ hỏng, nhiệm vụ Sơ nhập, trung thu | câu thoại, lựa chọn do script NPC truyền vào, `Giao dịch/yes`, đóng |
| `global_zahuodian.lua` (3 tạp hoá) | cửa hàng theo ngày/sự kiện, `zboss` | `Giao dịch`, đóng |
| `map_helper.lua` (8 script, lính cổng thành PT + BK) | Phong Vân Luận Kiếm, thủ thành, `skill_help` (`GetLastFactionNumber`), activity | câu chào, `map_help` nguyên bảng khu luyện công, `Tán gẫu` → `default_talk` của từng lính |
| `dicegame.lua` (2 chủ sòng) | đặt cược (`AskClientForNumber`, `OpenDice`) | câu chào, `help` |
| `路人_衙门卫兵.lua` (3 script) | nhánh sự kiện xuân | gọi `main_former` của từng NPC |
| `零贩功能.lua` (2 dược phiến) | `dofile`, `DailogClass`, mọi món theo sự kiện/đổi đồ | câu chào, đóng (option mua `Sale(151)` đã cắt ở T2-cities-fix2) |
| `钱庄功能.lua` (2 tiền trang) | `dofile`, hồng bao | thoại `main_proc` theo giới tính, đóng |
| `送信任务.lua` (2 dịch quan) | Tín sứ, đồng hành, **nhiệm vụ đưa thư** (cần `GetGameTime` cho thời gian chờ 2 giờ; bỏ riêng cooldown sẽ thành vòng farm 500 lượng) | câu chào, đóng |
| `洗pk的衙役.lua` (nha dịch BK) | tự thú/thăm tù (`GetPK`, `DisabledTeam`, `FuYuan_*`, map 208), `LeaveTeam` | câu chào, `SetFightState(0)`, đóng |
| `轻功_武师模板.lua` (võ sư Đạo Hương) | activity, nhiệm vụ thịt, chuyển kỹ năng ngũ hành, **nhánh GM phát vật phẩm khi `GetExtPoint(7)==320`** | khinh công: `education_fly` (đọc lại `GetTask(32)` vì mỗi callback chạy state mới), `yes`, `task_convert` |
| `seasonnpc.lua` (Dã Tẩu) | **chưa port** (hệ nhiệm vụ tasklink, `IncludeLib`, bảng task); stub tự viết đã bị xoá ở T2-cities-fix | không có |
| `路人_礼官.lua` (Lễ Quan) | **chưa port** (menu sự kiện, hơn 70 Include, `dofile`); stub tự viết đã bị xoá ở T2-cities-fix | không có |
| `路人_武林盟传人.lua` | phúc duyên, danh vọng, bang chiến, map sự kiện | câu chào, `OnAbout` (giải thích phúc duyên), đóng |
| `算命先生.lua` | Include `repute_head`; nhánh trả tiền xem danh vọng bị chặn trước `Pay` khi chưa có `GetRepute` | menu gốc |
| 3 xa phu (PT `CurStation=1`, BK `4`, Đạo Hương `13`) | `CityStationCommon`/`NewcomerStationCommon` và các mục phụ | menu trạm theo mẫu Thành Đô; Đạo Hương giữ kiểm cấp 5 |
| 10 đệ tử tiếp dẫn Đạo Hương | template server1 (7+ Include, tên phái pinyin) | `Include` script tuyển cùng phái của Ba Lăng trong repo (ở server1 hai thôn cũng dùng chung template) |
| thuyền phu PT, BK1, BK2 | mục cấp ≥50 `go_thd` (Đào Hoa đảo), `vantieu` (PT); Include autohang/activity | `WharfFun`, `OnCancel` |
| 2 dược điếm PT, BK | Include event teacherday + config, `refine`/`brew` | menu `Giao dịch` (`Sale(99, 1)` như server1) |
| dược điếm Đạo Hương | Include nhiệm vụ mới, mục `yboss`; `GetRestSec(6)` → `floor(GetRestTime()/FramePerSec)` khi `GetTimerId()==6` | toàn bộ nhiệm vụ Xạ Hương Hổ Cốt Cao |
| tạp hoá Đạo Hương | Include nhiệm vụ mới | main + `Sale(90)` |
| Tướng Quốc tự, Anh Tử (BK), trà điếm (Đạo Hương), hàng thịt (PT), tiêu cục (PT) | Include + khối hook `allbrother_0801_*` | thoại gốc |
| tiêu cục, Sầm Hùng, A Ngưu (PT) | nhánh `branch_*` của hệ nhiệm vụ mới + Include | thoại gốc |
| Phó Nam Băng (BK) | nhánh `funanbing` + Include; `nt_getTask/nt_setTask` → `GetTask/SetTask` | nhiệm vụ Kim Lăng Xuân |
| kỹ nữ 1, Trần Tam Bảo (BK) | Include + nhánh `task_level50_*`, `nt_getCamp` | thoại gốc, nhánh task 330 |
| Thuý Thuý (PT) | nhánh sự kiện 08/03/2008 (`GetLocalDate`) + Include | thoại gốc |
| Tiểu Lan, Tiểu Long (Đạo Hương) | Include `itemhead`, `RndItemProp`/`GetLucky` (đồ thưởng không có dòng thuộc tính); `AddRepute` + thông báo chỉ chạy khi hàm tồn tại | nhiệm vụ, `AddItem` |
| Bạch công tử, Lưu viên ngoại (BK) | nhánh cần danh vọng chỉ mở khi `GetRepute`/`GetReputeLevel`/`GetGameTime`/`AddRepute` tồn tại; Include `repute_head` | thoại mặc định và phần nhiệm vụ còn lại |
| ăn mày BK | `(2 ^ n) * 100` bọc `floor` (Lua 5.4 trả float, nhãn hiện `100.0`) | nhiệm vụ Kiếp Phú Tế Bần |
| Tô Trung (Đạo Hương) | `MsgPlayer` (lỗi chính tả ở server1) → `Msg2Player` | nguyên |
| `infocenter.lua` (Đạo Hương) | Include `infocenter_head` | nguyên |

### Engine (`lua_vm.rs`)

- `GetByte(v, n)`, `SetByte(v, n, b)` theo `LuaGetByte`/`LuaSetByte` (`shared/Core/Src/ScriptFuns.cpp:119-153`): số nguyên 32 bit có dấu, `n` 1..4, ngoài khoảng thì trả 0 / trả nguyên giá trị; byte 4 dịch số học nên `GetByte(-1, 4) = -1`.
- `AddNote(...)` theo `LuaAddNote` (`ScriptFuns.cpp:739`): bản gốc chỉ gửi `UI_NOTEINFO` cho client, không đổi state server ⇒ no-op (protocol hiện chưa có UI note).
- `GetItemCount(id | tên)` theo `LuaGetTaskItemCount` (`ScriptFuns.cpp:1607`): callback riêng từ T2-cities-fix, xem mục đó.
- `Include` đường dẫn tương đối: tìm trong thư mục của script đang chạy trước (bản gốc ghép với cwd = thư mục script, `ScriptFuns.cpp:916`); không có thì giữ hành vi cũ là tính từ gốc data (header Tống Kim đang nằm ở gốc `data/server` và test mission phụ thuộc điều này).

### Test

- `lua_vm::tests::t2_cities_loaded_world_talker_scripts_all_exist_and_run_main`: tự suy script từ mọi world nạp được, **trừ** danh sách tường minh `NOT_YET_COVERED` gồm 17 world đang còn lỗi ngoài phạm vi (bảng dưới) — world nạp mới sau này tự vào test. Trừ thêm 2 đường dẫn script trong `NOT_YET_PORTED` (Dã Tẩu, Lễ Quan), mọi script phải tồn tại và `main` trả `Ok`; riêng 306 script của 8 world trong phạm vi còn phải ra hội thoại hoặc shop (không qua được bằng cách thiếu `main`). (Cập nhật sau T2-hub: `NOT_YET_COVERED` còn 15 world vì 11/25 đã vào phạm vi, số trong phạm vi 376 distinct/373 chạy được; sau T2-sects ở cuối file: `NOT_YET_COVERED` còn **8 world** vì 13/49/103/115/131/154/183 đã vào phạm vi, số trong phạm vi nay là **437 distinct/431 chạy được** với 6 đường dẫn `NOT_YET_PORTED`; sau T2-rest ở cuối file: `NOT_YET_COVERED` rỗng, 8 world 59/61/62/81/85/86/87/91 đã vào phạm vi, số trong phạm vi **463 distinct/456 chạy được** với 7 đường dẫn `NOT_YET_PORTED`. **Cập nhật sau M-talker-allworlds (cuối file):** bỏ `NOT_YET_COVERED`/`CITIES`; test phủ mọi world nạp được có talker = **39 world, 517 distinct/510 chạy được**, **501** script phải ra dialog/shop, 7 `NOT_YET_PORTED` + 9 ngoại lệ không thoại tường minh theo đường dẫn.)
- Engine: `get_byte_and_set_byte_follow_the_original_int32_layout`, `get_item_count_reports_task_items_by_id`, `add_note_is_client_only_and_changes_no_server_state`, `relative_include_prefers_the_running_script_directory_and_falls_back_to_the_data_root`.
- Giao thức, NPC thật: `listen::tests::city_boatman_of_jiangjin_speaks_vietnamese_through_the_overlay_and_can_be_declined` (world 20, script Hán gốc, câu và nhãn ra tiếng Việt qua `overlay.tsv`, chọn “Không đi”); `listen::tests::city_blacksmith_and_coachman_of_bianjing_talk_with_ported_scripts_over_protocol` (world 37, script port vốn đã là tiếng Việt nên khẳng định đúng nội dung gốc, không qua khoá overlay; thợ rèn đóng thoại rồi mở shop 7, xa phu chọn “Không cần đâu”; tiền/vị trí không đổi).
- Hồi quy: không đổi kỳ vọng của test cũ nào.

### Còn lại đã biết

World ngoài phạm vi, số script thoại distinct còn lỗi (đo sau lát này, chưa sửa):

| World | Lỗi / distinct | Nguyên nhân |
|---|---:|---|
| 11 Thành Đô | 59 / 65 | file thiếu (trước lát 64; 5 file dùng chung với PT/BK đã có). Các lát trước chỉ test thoại xa phu — **đã đóng ở T2-hub (mục cuối file): 62/65 chạy `main` được, 3 đường dẫn loại trừ tường minh** |
| 25 Đường Môn | 8 / 8 | file thiếu — **đã đóng ở T2-hub (mục cuối file): 8/8 chạy `main` được** |
| 13 Nga Mi, 49 Thiên Nhẫn | 10 / 11, 8 / 9 | file thiếu (chỉ trainer đã có) |
| 103 Thiếu Lâm, 115 Cái Bang, 131 Côn Lôn, 154 Thúy Yên, 183 Ngũ Độc | 7/7, 9/10, 10/11, 8/8, 5/5 | file thiếu |
| 59, 61, 62 Thiên Vương | 7/14, 1/1, 1/1 | file con của `Include` tương đối chưa port (`*_Default` nil) |
| 81, 85, 86, 87 Võ Đang; 91 Kê Quán động | 3/6, 1/1, 1/1, 1/1; 1/1 | như trên |

Ghi chú trạng thái sau T2-sects (mục cuối file): các dòng 13/49/103/115/131/154/183 và các dòng 11/25 ở trên đã đóng; `NOT_YET_COVERED` khi đó còn 8 world 59, 61, 62, 81, 85, 86, 87, 91. **Cập nhật sau T2-rest:** 8 world này đã vào phạm vi, `NOT_YET_COVERED` rỗng; world 62 chỉ loại trừ tường minh script `twnpc10` (không loại world), tổng trong phạm vi 463 distinct/456 chạy được. **Cập nhật sau M-talker-allworlds (cuối file):** mọi world nạp được có talker (39 world) = **517 distinct/510 chạy được**, **501** script checked dialog/shop, 9 ngoại lệ no-dialog tường minh.

Trong phạm vi, Dã Tẩu và Lễ Quan không chạy (thiếu file). Các mục sau `main` chạy nhưng chức năng chưa đầy đủ: phúc duyên, đưa thư, tự thú PK, cược xúc xắc, Đào Hoa đảo từ thuyền phu, truy nã ở nha môn (`OpenAllTask`…, hiện không tới được vì server1 đã comment đường vào), danh vọng (`AddRepute`/`GetRepute`/`ReturnRepute`), `AddOwnExp` (ăn mày PT, nhánh server1 đã comment). Test chỉ bảo đảm `main` với nhân vật mặc định; các nhánh theo task/cấp/vật phẩm và callback sâu chưa được phủ hết.

Ghi nhận dữ liệu nguồn: các dược điếm ở server1 đã bị chủ server đó đổi shop sang `Sale(99, 1)` (comment trong file ghi giá trị cũ 12/9/91); lát này giữ nguyên như server1.

`HANDOFF.md` không sửa: không có câu nào nói hội thoại các thành phố chưa kiểm chứng. Commit local-only, chưa push.

## T2-cities-fix — shop ngoài catalog, bỏ stub thoại tự viết, GetItemCount theo tên

### buysell.txt

Nối 61 dòng vào cuối `data/server/settings/buysell.txt` (dòng file 93..153), lấy từ `server1/settings/buysell.txt`, đổi LF → CRLF, giữ GBK. 92 dòng cũ giữ nguyên từng byte.

Trạng thái hiện tại (sau T2-cities-fix2): dòng file 93..153 của repo bằng nguyên văn dòng 93..153 của server1, và `Sale(N)` mở dòng file N+1 như bản gốc. `Sale(99)` mở dòng 100 (shop dược điếm của server1); `Sale(100)` mở dòng 101, chỉ có code 683..686, ngoài catalog.

Kết quả: `Sale(99)` từ 0 lên 20 goods tra được template.

Chưa thông, giữ script nguyên và loại trừ tường minh trong test (`EMPTY_SHOPS`):

- `Sale(97)` (thiệp chúc, 2 tạp hoá PT/BK, code chết không tới được qua `main`): dòng 98 chỉ có code 648..654, ngoài catalog.
- `Sale(151)` (option mua ở 2 dược phiến) không còn: option đã cắt ở T2-cities-fix2 và 151 không còn trong `EMPTY_SHOPS`.

Catalog repo có 500 template trang bị, không có thiệp hay mặt nạ. Port template cần sửa `ItemCatalog` (ngoài phạm vi), và không có shop repo tương đương về goods.

### Lỗi sẵn có của shop, chưa sửa

- `ItemCatalog::shop_goods` map code trong `buysell.txt` thẳng thành `templates[code - 1]`, không qua `goods.txt`. Vì vậy `Sale(99)` **có hàng nhưng là vũ khí** (铁匕首, 钢剑, 青峰剑…), không phải thuốc. Test ở đây chỉ chứng minh shop không rỗng, không chứng minh đúng mặt hàng.

Cần một lát engine riêng. (Lỗi lệch chỉ mục `id` / `id - 1` đã sửa ở T2-cities-fix2.)

**Trạng thái hiện tại:** đã đóng ở mục M-shop-goods (cuối báo cáo); đoạn trên giữ làm ghi chú lịch sử.

### Bỏ 2 stub

Xoá `script/Global/seasonnpc.lua` và `script/Global/路人_礼官.lua`: nội dung hai file do worker T2-cities tự viết, không có ở server1. Bản gốc là hệ quest daily và menu sự kiện, chờ lát riêng. **Giới hạn đã biết:** NPC Dã Tẩu và Lễ Quan ở world 1, 37, 101 lại lỗi lua khi nói chuyện như trước T2-cities.

Test loại trừ đúng hai đường dẫn này bằng `NOT_YET_PORTED` và fail nếu file xuất hiện lại hoặc không còn NPC nào tham chiếu. 17 world trong `NOT_YET_COVERED` giữ nguyên lúc đó (sau T2-hub còn 15 world, sau T2-sects cuối file còn 8 world: 11/25/13/49/103/115/131/154/183 đã đóng; sau T2-rest cuối file `NOT_YET_COVERED` rỗng vì 59/61/62/81/85/86/87/91 cũng đã vào phạm vi, còn 7 đường dẫn `NOT_YET_PORTED`). Số liệu trong phạm vi ở thời điểm T2-cities-fix: 308 script distinct, 306 chạy được, 2 chưa port. **Sau M-talker-allworlds:** mọi world nạp được có talker = 39 world, 517 distinct/510 chạy được, 501 checked dialog/shop, 9 ngoại lệ no-dialog.

### GetItemCount

Bảng tên ↔ id có trong repo: `data/server/settings/item/questkey.txt` (`QUESTITEM_TABFILE`, cột `名称` → `具体类别`, chỉ đọc). Callback riêng `cb_get_item_count`: đối số chuỗi tên → đếm khoá tên cộng khoá id tra từ bảng, chuỗi không có trong bảng → 0 (từ T2-cities-fix2); đối số số → đếm khoá id. `HaveItem` không đổi.

### Test

- `t2_cities_loaded_world_talker_scripts_all_exist_and_run_main`: thêm quét literal `Sale(<id>)` (bỏ comment `--`) trong 306 script và Include bắc cầu của chúng, khẳng định `shop_goods(id)` không rỗng trừ 97 (code chết); loại trừ tự fail khi id có hàng hoặc không còn được gọi. (Sau M-talker-allworlds cuối file: quét mở rộng cho 501 script checked, vẫn chỉ `Sale(97)` là ngoại lệ.)
- `get_item_count_by_name_counts_the_questkey_id_as_well`: dùng `questkey.txt` thật, `AddEventItem(1)` rồi đếm bằng `大曼陀罗花`, cộng với khoá tên, và trường hợp tên không tồn tại.

Commit local-only, chưa push.

## T2-cities-fix2 — chỉ mục shop theo bản gốc, cắt option buyMTT, GetItemCount chuỗi

### Chỉ mục shop

Bản gốc: `LuaSale(N)` gọi `OpenSale(N - 1)` (`ScriptFuns.cpp:1065`) và `m_SellItem[i]` đọc dòng file `i + 2` (`KBuySell.cpp`), tức `Sale(N)` mở dòng file N+1. `ItemCatalog::shop_goods` trước lấy `buy_rows[N]` (dòng N+2), nay lấy `buy_rows[N - 1]`; `N <= 0` hoặc `N` quá số dòng trả rỗng.

| Shop mẫu | Trước (dòng file → template) | Sau (dòng file → template) |
|---|---|---|
| `Sale(37)` thợ rèn Ba Lăng | 39 → 17 món: 155, 156, 185, … 445 | 38 → 6 vũ khí: 25, 35, 45, 55, 65, 75 |
| `Sale(38)` | 40 → 7 món | 39 → 17 món: 155, 156, 185, … 445 |
| `Sale(39)` | 41 → 6 món | 40 → 7 món: 0, 1, 5, 6, 15, 20, 21 |
| `Sale(7)` thợ rèn Biện Kinh | 9 → 19 món | 8 → 20 món |
| `Sale(10)` | 12 → 17 món | 11 → 8 món |
| `Sale(90)` tạp hoá Đạo Hương | 92 → 7 món | 91 → 17 món |
| `Sale(99)` dược điếm PT, BK | 101 (bản trùng của server1 dòng 100) → 20 món | 100 → 20 món |

### buysell.txt

Dòng file 101 trước là bản trùng của server1 dòng 100 (bù tay cho chỉ mục lệch), nay thay bằng nguyên văn server1 dòng 101. So byte (bỏ ký tự xuống dòng) với `server1/settings/buysell.txt`: dòng 93..153 khớp toàn bộ. Không sửa dòng nào khác.

### Option buyMTT

Bỏ option `Mua Mảnh Thiên Thạch Toái Phiến./buyMTT` khỏi `main` của `script/Global/零贩功能.lua` và bỏ handler `buyMTT` (chỉ chứa `Sale(151)`). Lý do: goods của shop này không có trong catalog repo và không có shop thật tương đương. `Sale(97)` vẫn ở `EMPTY_SHOPS`: nó nằm trong `BuyChristmasCard` của 2 tạp hoá, không option nào của `main` dẫn tới, là code chết chứ không phải ngoại lệ che lỗi tới được.

### GetItemCount

Đối số chuỗi chỉ đếm khi tra được id trong `questkey.txt` (khoá tên + khoá id); không tra được → 0, kể cả khi đang giữ vật phẩm dưới đúng khoá tên đó. Đối số số không đổi. Kiểu đối số được đọc trước `read_str`, vì `lua_tolstring` đổi số trên stack thành chuỗi. `HaveItem` không đổi.

Khác bản gốc đã biết: chuỗi số như `"351"` ở đây trả 0 theo spec của lát này, nhưng bản gốc rẽ nhánh bằng `lua_isnumber` (Lua 4 chuyển chuỗi số thành số) nên sẽ đếm id 351. Chưa có script nào trong repo gọi `GetItemCount` với literal chuỗi số.

### Backlog đã biết, không sửa ở lát này

`shop_goods` map code buysell thẳng thành `templates[code - 1]`, không qua `goods.txt` (lỗi engine có từ trước M1), nên dược điếm bán dao kiếm. Test `Sale(99)` chỉ khẳng định không rỗng.

**Trạng thái hiện tại:** đã đóng ở mục M-shop-goods (cuối báo cáo); đoạn trên giữ làm ghi chú lịch sử.

### Test

- `item::tests::shop_goods_opens_the_same_buysell_row_as_the_original_sale` (mới): goods của 37/38/39, dòng 100 và 101, các id ngoài khoảng.
- `baling_smith_sale_via_real_npc_talk_without_jx_dev`: khẳng định đúng 6 vũ khí, template 375 (của dòng lệch cũ) bị `no_goods`, mua template 25.
- `city_blacksmith_and_coachman_of_bianjing_talk_with_ported_scripts_over_protocol`: thêm `shop 7 20`.
- `get_item_count_by_name_counts_the_questkey_id_as_well`: thêm tên ngoài bảng đang được giữ (0, `HaveItem` 1), `"351"` (0) và `351` (1).

Commit local-only, chưa push.


## M-shop-goods — shop_goods phân giải qua goods.txt như KBuySell::Init

### Cơ chế gốc

`KBuySell::Init` (`original-jxonline-minhphung/shared/Core/Src/KBuySell.cpp:61-153`) nạp `buysell.txt` và `goods.txt`. Mỗi dòng dữ liệu của `goods.txt` (bắt đầu dòng file 2, `k = 0..nHeight-1`) đọc 5 cột: 1 `道具种类` (genre), 2 `具体类别` (detail), 3 `详细类别` (particular), 4 `五行属性` (series req), 5 `等级` (level). Sau đó `switch (nGenre)`:

- `item_equip` (0): `ItemGen.Gen_Equipment(detail, particular, series, level, ...)` (`KItemGenerator.CPP:193-292`). Bảng chọn theo `detail` (`melee` 0, `range` 1, `armor` 2, `ring` 3, `amulet` 4, `boot` 5, `belt` 6, `helm` 7, `cuff` 8, `pendant` 9, `horse` 10 — `KBasPropTbl.CPP`), bản ghi trong bảng có chỉ mục `particular * 10 + level - 1`.
- `item_medicine` (1): `Gen_Medicine(detail, level, ...)` (`KItemGenerator.CPP:92-130`), bảng `potion.txt` (genre 1), chỉ mục `detail * 5 + level - 1` (bỏ qua `particular`; dữ liệu thật có particular 0).
- `item_townportal` (5): `Gen_TownPortal` (`KItemGenerator.CPP:872-889`) luôn lấy `GetTownPortalRecord(0)` = dòng đầu `TownPortal.txt`.
- `item_task` (4): không có case trong switch của `KBuySell::Init` (rơi vào `default: break`), nhưng goods repo có 3 dòng genre 4 (code 447/448/449) trỏ `questkey.txt`. `questkey.txt` vẫn được nạp làm template theo `(genre 4, detail=具体类别, particular=详细类别, level=1)` nhưng `shop_goods` không tra genre 4 (xem M-shop-goods-fix).

Mã trong `buysell.txt` là chỉ mục 1-based vào các dòng dữ liệu `goods.txt`: `m_SellItem[i][j] = raw - 1` (`KBuySell.cpp:123-141`), rồi `Buy` dùng `m_Item[nIdx]` (`KBuySell.cpp:168-173`). Không phải mã trực tiếp vào file item.

### Cách nạp mới trong `ItemCatalog::load`

Dùng `DataRoot`/`TabFile` đọc header thật của `settings/goods.txt` (`道具种类`, `具体类别`, `详细类别`, `五行属性`, `等级`, 539 dòng dữ liệu) và header thật các bảng item.

Giữ nguyên 0..499 của `templates` như cũ (đúng thứ tự 10 file cũ: `meleeweapon`, `rangeweapon`, `armor`, `ring`, `amulet`, `boot`, `belt`, `helm`, `cuff`, `pendant`) nên chỉ số cũ trong túi đồ/DB không đổi. Các bảng item thật còn lại của `settings/item/` được **thêm vào cuối**:

| Khoảng chỉ mục | File | Số template | Ghi chú |
|---|---|---:|---|
| 0..499 | 10 file trang bị cũ | 500 | giữ nguyên từng chỉ số |
| 500..559 | `horse.txt` | 60 | genre 0 detail 10 (không còn clamp detail về 9) |
| 560..584 | `potion.txt` | 25 | genre 1, `detail`=`具体类别`, `particular`=`详细类别`, `level`=`等级`, `req_level=1`, không parse cột 药品 (chưa dùng cho shop) |
| 585..825 | `questkey.txt` | 241 | genre 4, `detail`=`具体类别`, `particular`=`详细类别`, `level=1`, `price=100` mặc định, stats 0 |
| 826 | `TownPortal.txt` | 1 | genre 5, `detail=TOWN_PORTAL_DETAIL` (100), `particular=0`, `level=1`, giá 500, `obj_idx=38`; vẫn giữ `town_portals` riêng cho `make_town_portal`/`is_town_portal` |

Tổng 827 template, không đổi 500 id cũ. Không nạp các bảng phụ trợ: `ArmorRes.txt`, `HelmRes.txt`, `HorseRes.txt`, `MeleeRes.txt`, `RangeRes.txt` (chỉ là bảng ánh xạ bộ phận, không có template vật phẩm) và `magicattrib.txt` (đã nạp riêng vào `magic_rows`).

Khóa tra cứu là `(genre, detail, particular, level)` (đủ 4 trường; `level` bắt buộc vì thuốc và trang bị trùng `(genre,detail,particular)` qua nhiều cấp: ví dụ 5 mức 金创药 cùng `(1,0,0)`). Đã đối chiếu toàn bộ 827 dòng nạp được: 827 khóa phân biệt, **0 trùng khóa** (đây là số khóa nạp vào catalog; shop chỉ tra các khóa genre 0/1/5); nếu có trùng khóa trong bảng thì `HashMap::entry(...).or_insert` giữ dòng nạp trước (thứ tự file cố định: 10 file cũ → `horse` → `potion` → `questkey` → `TownPortal`). Có lưu `series` (`五行属性`) trong `GoodsRow` nhưng không dùng để chọn template, giống C++ (`SetSeries` chỉ gắn series cho vật phẩm).

`shop_goods(Sale(N))` vẫn lấy `buy_rows[N-1]` (ngữ nghĩa đã sửa ở T2-cities-fix2), với mỗi code: `goods_rows[code-1]` → khóa 4 trường → chỉ số template. Code âm/0/quá số dòng goods hoặc không có trong map bị bỏ qua an toàn (không panic). Shop list (`shop_lines`, `choose`/`Sale` outcome) và buy command (`listen.rs` kiểm `shop_goods(sale).contains(&tpl_idx)`) dùng chung `shop_goods`, nên cả hai đường nhất quán.

Số code bị bỏ trên toàn bộ 152 dòng `buysell.txt`: 2244 code, 1169 bị bỏ (59 Sale), tất cả do code vượt quá 539 dòng `goods.txt` của repo (0 trường hợp có dòng goods hợp lệ mà thiếu template). Trong phạm vi shop mẫu: `Sale(99)` có 22 code, bỏ 2 code 656 và 2108, trả 20 thuốc; `Sale(97)` bỏ cả 7 code 648..654; `Sale(100)` bỏ cả 4 code 683..686; `Sale(101)` bỏ cả 12 code.

`roll_equip_drop` giữ pool 500 template trang bị cũ (`legacy_equipment_len`) để không đổi hành vi drop trước đây.

### Shop mẫu trước/sau

| Shop | Trước (map thẳng `templates[code-1]`) | Sau (qua goods.txt) |
|---|---|---|
| `Sale(37)` thợ rèn Ba Lăng | `[25,35,45,55,65,75]` = 杆棒, 豹尾枪, 狼牙锤, 鸳鸯刀, 飞蝗镖, 桃花刀 (cấp 6) | `[0,10,20,30,40,50]` = 铁匕首, 腰刀, 烧火棍, 铁枪, 蒜头锤, 峨嵋刺 (cấp 1); goods code 26/36/46/56/66/76 = detail 0, particular 0..5, level 1 |
| `Sale(38)` tạp hoá Ba Lăng | 17 món `[155,156,185,186,255,256,275,276,305,306,315,316,345,355,365,375,445]` | 17 món `[130,131,160,161,360,361,380,381,260,261,270,271,300,310,460,470,826]` (16 trang bị + 土地符 code 446) |
| `Sale(39)` dược điếm Ba Lăng | 7 vũ khí `[0,1,5,6,15,20,21]` | 7 thuốc `[560,561,565,566,575,580,581]` = 金创药(小), 金创药(中), 凝神丹(小), 凝神丹(中), 三花散, 青牛解毒散, 藿香正气丸 |
| `Sale(99)` dược điếm PT/BK | 20 vũ khí (templates 0..14,20..24; code 656/2108 bỏ) | 20 thuốc `[560..574,580..584]` = 20 thuốc trong `potion.txt` (金创药…龙延化毒丹); không còn vũ khí nào; vẫn bỏ code 656/2108 |
| `Sale(41)` | code 446 → template 445 赤血钗 | code 446 → template 826 土地符 |
| `Sale(50)` / `Sale(81)` / `Sale(82)` | code 447/448/449 → template trang bị sai | code 447/448/449 là genre 4 → bỏ qua, shop rỗng (sửa ở M-shop-goods-fix) |
| `Sale(7)` / `Sale(10)` / `Sale(90)` | 20 / 8 / 17 món, chỉ số lệch cấp | 20 / 8 / 17 món, chỉ số đúng goods (ví dụ `Sale(10)` cũ `[36..49]` nay `[11,12,13,14,21,22,23,24]`) |

`Sale(37)` đổi template id so với T2-cities-fix2: bản cũ `[25..75]` là các vũ khí cấp 6 lấy theo map thẳng (sai so với goods: code 26 là detail 0/particular 0/level 1), còn C++ `Gen_Equipment` cho đúng dòng level 1 nên chỉ số đúng là `[0,10,20,30,40,50]`; số món vẫn 6 và vẫn là 6 vũ khí.

### Test

- `item::tests::shop_goods_opens_the_same_buysell_row_as_the_original_sale`: cập nhật kỳ vọng theo goods; kiểm 500 template cũ giữ chỉ số (铁匕首 0, 杆棒 25, 赤血钗 445, 羊脂白玉 499), template mới bắt đầu 500 (劣黄马), thuốc 560..584, 土地符 826; `Sale(37/38/39/99)` đúng chỉ số và tên; `Sale(99)` chỉ gồm thuốc; `Sale(100)` và id ngoài khoảng rỗng.
- `item::tests::shop_goods_skips_codes_without_goods_row_or_template`: `Sale(99)` 22 code chỉ trả 20 (bỏ 656, 2108); xoá một khóa trong bản clone để giả lập goods có dòng nhưng thiếu template → code đó bị bỏ, các code còn lại vẫn trả.
- `baling_smith_sale_via_real_npc_talk_without_jx_dev`: cập nhật goods `Sale(37)` thành `["0","10","20","30","40","50"]` và mua `buy 37 0`; template 375 vẫn `no_goods`.
- `baling_pharmacy_talk_opens_real_potions_and_buy_puts_potion_in_bag` (mới, giao thức thật): đặt nhân vật tại (51150,102713) cạnh 吴神医 (script `巴陵县_药店老板对话.lua`), `talk` → `choose 0` mở `shop 39 7` với 7 thuốc thật (goods id `560,561,565,566,575,580,581`), `buy 39 561` tốn 100 lượng, túi có `金创药（中）` detail 0 particular 0 level 2 price 100.
- `t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` vẫn qua; `EMPTY_SHOPS` giữ `Sale(97)` vì goods vẫn ngoài 539 dòng.

Commit local-only, chưa push.


## M-shop-goods-fix — đóng hai BLOCK của verifier trên 7dc6f5c6d

### BLOCK 1: shop chỉ phân giải genre {0, 1, 5}

`KBuySell::Init` (`original-jxonline-minhphung/shared/Core/Src/KBuySell.cpp:94-117`):

```cpp
switch(ItemGenerator.nGenre)
{
case item_equip:      ItemGen.Gen_Equipment(...);  break;
case item_medicine:   ItemGen.Gen_Medicine(...);   break;
case item_townportal: ItemGen.Gen_TownPortal(...); break;
default:
    break;
}
```

`ITEMGENRE` (`KItem.h:44-53`): `item_equip` 0, `item_medicine` 1, `item_mine` 2, `item_materials` 3, `item_task` 4, `item_townportal` 5. `ItemCatalog::shop_goods` nay bỏ qua goods row có genre ngoài {0, 1, 5}. Khóa genre 4 vẫn giữ trong `goods_lookup` và template questkey giữ nguyên chỉ số (585..825, 土地符 vẫn 826); chỉ chặn ở bước tra goods của shop. `Sale(50)`, `Sale(81)`, `Sale(82)` trả rỗng; lệnh `buy` dùng chung `shop_goods` nên cũng không mua được.

### BLOCK 2: chỉ genre 0 được mặc

- `ItemTemplate.genre` gán theo file nạp: 10 file trang bị + `horse.txt` = 0, `potion.txt` = 1, `questkey.txt` = 4, `TownPortal.txt` = 5.
- `ItemInstance` không lưu template id, nên `ItemCatalog::item_genre` suy genre lúc runtime bằng cách khớp `(name, detail, particular, level, icon)` với catalog; không khớp template nào thì coi là genre 0 (hành vi cũ). Không đổi schema DB.
- `PlayerStats::equip_from_bag` nhận thêm catalog và trả `invalid_slot` (reason sẵn có) khi genre != 0, trước khi chạm túi/trang bị.
- Client: `inv_ui::bag_click_equips` gửi `use` cho item có icon dưới `\spr\item\medecine\` (24/25 dòng `potion.txt`; không icon trang bị nào nằm trong thư mục này).

### Giới hạn đã biết

- `Sale(44)`, `Sale(45)`, `Sale(46)`, `Sale(49)` bán ngựa (genre 0 detail 10, đúng catalog gốc). Mua được nhưng chưa dùng được: chưa có slot/cưỡi ngựa, `equip_slots_for_detail(10)` rỗng và client gửi `use` → `fail not_usable`. Chờ lát hệ thống cưỡi ngựa.
- 月饼 (`potion.txt`, detail 3 level 3) dùng icon `\spr\item\special\月饼.spr`, ngoài nhóm icon medicine: client trước đây giữ hành vi cũ (gửi `equip`), server từ chối `invalid_slot`; từ M-item-use client gửi `use` và server uống được như thuốc thường. Questkey có detail 0..9 vẫn gửi `equip` và bị từ chối như thế.
- Thuốc uống qua `use` đã cài ở M-item-use (cuối file): hồi HP/MP theo thời gian đúng `LifePotionV`/`ManaPotionV`, stamina cộng thẳng, giải độc trừ damage độc; item không khớp template thuốc vẫn `fail not_usable` như cũ.
- Thuốc đã lỡ mặc trước bản sửa này không bị tự tháo; chưa có migration.

### Test

- `item::tests::shop_goods_resolves_only_genres_handled_by_kbuysell_init`: `Sale(50/81/82)` rỗng dù khóa questkey vẫn có trong map; mọi shop chỉ trả template genre 0/1/5; `Sale(99)` 20 thuốc; `Sale(37)` `[0,10,20,30,40,50]`.
- `item::tests::item_genre_is_recovered_for_every_loaded_template`: suy đúng genre cho cả 827 template.
- `listen::tests::equip_rejects_real_potions_and_still_wears_genre_zero_gear_over_protocol`: cả 25 thuốc thật → `fail invalid_slot`, túi và trang bị không đổi; vũ khí genre 0 mặc được.
- `inv_ui::tests::bag_click_uses_medicine_and_equips_gear`: thuốc → `use`, vũ khí/áo → `equip`, 月饼 → `use` (từ M-item-use), 土地符 → `use`.
- Không test cũ nào phải đổi kỳ vọng (chưa test nào kỳ vọng shop bán genre 4); các test `player.rs` chỉ truyền thêm `ItemCatalog::default()`.

Commit local-only, chưa push.

## T2-hub — smoke hội thoại NPC Thành Đô (11) và Đường Môn (25)

### Phạm vi và phương pháp

Mọi NPC talker của Thành Đô (world 11) và Đường Môn (world 25) đã nạp, có script thật trong `Region_S` (`kind == 3`, script khác rỗng), phải chạy `main()` qua engine thật mà không fail vì thiếu file/Include/hàm (riêng nhánh nhiệm vụ Tôn Uyển còn gọi `Msg2Note` chưa cài — đã vá ở T2-hub-fix cuối file). Mẫu như T2-cities: distinct script suy từ region data thật, chạy `run_script("main", ...)` với nhân vật mặc định `grant_view(&tables, 0, 0)` đặt đúng world; file thiếu port từ server1 (chỉ đọc) cùng đường dẫn, giải mã theo từng đoạn lexical (comment: GB18030 strict được thì giữ chữ Hán, không được thì TCVN3; literal thoại: TCVN3→Unicode theo `TCVN3_TABLE` đã duyệt, byte `0x85/0x93/0x94` theo cp1252 `…“”`; đường dẫn Include dạng `.lua`: GB18030), UTF-8 + BOM, CRLF, bỏ marker `<#>`. Không nạp map mới; không sửa `Region_S`/`NpcS`/settings/client; không sửa script ngoài world 11/25.

### Kiểm kê trước / sau (engine thật, nhân vật mặc định)

| World | Distinct script | OK `main` trước | File thiếu trước | OK `main` sau | Còn loại trừ tường minh |
|---|---:|---:|---:|---:|---:|
| 11 Thành Đô | 65 | 4 | 61 | 62 | 3 |
| 25 Đường Môn | 8 | 0 | 8 | 8 | 0 |

Cả hai world đều không có lỗi Include-con/lỗi-logic-script ở lớp đầu và không có lỗi hàm-chưa-cài trên các nhánh `main` với nhân vật mặc định (một ngoại lệ nằm ở nhánh sâu theo task — `Msg2Note` của Tôn Uyển — đã vá ở T2-hub-fix cuối file): lỗi trước sửa toàn bộ là file thiếu (61/65 và 8/8); các script đã có ở world 11 (`算命先生`, `路人_武林盟传人`, `汴京_乞丐`, xa phu Thành Đô) chạy `main` ngay. Sau khi port thô, lớp lỗi thứ hai giống T2-cities nằm sau "file thiếu": hook `allbrother_0801_*` (6 script), nhánh nhiệm vụ phụ tuyến `branch_*`/`newtask_head` (3 script), Include `dragonfive` (1 script), Include `missions/autohang` + `aexp_gotothd` (1 script), tên phái pinyin `"tangmen"`/`"emei"` (8 script), và nhánh cần danh vọng gọi `GetRepute`/`GetGameTime`/`AddRepute` chưa có trong engine (guard tại chỗ). Không cần cài hàm engine mới nào trong lát này.

### File đã thêm (68 file, UTF-8+BOM, CRLF)

- **58 script NPC Thành Đô** thiếu: 36 file trong `成都/成都/职能npc/` (gồm `职能_船夫`, `职能_药贩子` và 34 file `西南北区-成都府--*对话`) và 22 file trong `成都/成都/路人npc/` (`路人1`–`路人23` trừ các số không có instance).
- **8 script NPC Đường Môn**: `tmnpc01`–`tmnpc04` (mỗi thư mục một file) và `唐门帮助npc`, `唐门_卖兵器的对话`, `唐门_卖装备的对话`, `唐门_卖药的对话`.
- **2 file Include phụ**: `script/global/repute_head.lua` (port nguyên từ server1; chỉ dùng `GetLevel`/`floor`, định nghĩa `ReturnRepute`/`GetReputeLevel`/`GetReputeStr` thuần) và `script/config/cfg_features.lua` (2 hằng số ASCII) vì 药店老板 `Include` file này.
- Include tái dùng bản đã có trong repo từ T2-cities, không port lại: `map_helper`, `global_zahuodian`, `global_tiejiang`, `dicegame`, `零贩功能`, `送信任务`, `Station`.
- File Lua trong repo: 1115 → **1183**. Không sửa script nào đã có sẵn ngoài các adapt ghi dưới (chỉ trong file mới port).

### Từng chỗ cắt / adapt

| Script | Cắt hoặc đổi | Giữ lại |
|---|---|---|
| `tmnpc01`–`tmnpc04`, 路人15 书生, 路人20 茶摊老板 (6 file) | Include `findnpctask.lua` và khối `if allbrother_0801_CheckIsDialog(...)` ở đầu `main` (hook sự kiện xuân 2008, cần `GetLocalDate` chưa có); để lại comment `-- T2-hub: cắt ...` tại chỗ | toàn bộ thoại/nhiệm vụ gốc còn lại |
| 路人8 邹长久, 路人13 贺兰芝 | Include `branch_xiepaitasknpc`/`branch_zhengpaitasknpc` + `newtask_head`, và nhánh `if nt_getTask(...) ~= 0 then branch_*()` | câu `Say` gốc của nhánh `else` thành toàn bộ `main` |
| 镖局老板 | Include `branch_zhonglitasknpc`/`newtask_head`; option "làm nhiệm vụ phụ tuyến" và hàm `branch_branchlengqiang` (`nt_getTask`/`branch_lengqiang`); `Say` 3 option → 2 option | nhiệm vụ cấp 40 Nga Mi `emei_fourtytask` nguyên văn, đóng thoại |
| 唐门帮助npc | Include `dragonfive.lua` (hệ nhiệm vụ giáo dục tân thủ, 6 Include con); option "Đối thoại với Long Ngũ" ở nhánh giữa; `Say` 7 option → 6 | `org`/`member`/`config`/`task1`/`task3`, `map_help` qua `map_helper` đã có |
| 职能_船夫 | Include `missions/autohang/function.lua`; nhánh `GetLevel() >= 50` + hàm `go_thd`/`aexp_gotothd` (đi Đào Hoa đảo) | `Talk` "Không biết bao giờ ở đây mới có một bến tàu!", `OnCancel`, Include `Station` |
| `tmnpc01`–`tmnpc04`, 3 script bán hàng Đường Môn, 信相寺慈云法师 | tên phái pinyin `"tangmen"` → `"唐门"`, `"emei"` → `"峨嵋派"` (khớp tên phái repo lưu, như adapt M-obj3) | logic so `GetFaction()` giữ nguyên |
| 路人2 肖婆婆, 采药少女 | nhánh cần danh vọng chỉ mở khi hàm tồn tại: thêm `GetRepute and GetReputeLevel and (...)` (và `GetGameTime and (...)` cho cooldown) vào điều kiện `elseif`, đúng mẫu guard của T2-cities | các nhánh nhiệm vụ còn lại nguyên văn |
| 采药少女, 衙门差役, `tmnpc04` | `AddRepute(...)` → `if AddRepute then AddRepute(...) end`; `date("%d")`/`date("%Y%m%d")` → `os.date(...)` (Lua 5.4 không có global `date` kiểu 5.0; cùng ngữ nghĩa local, như adapt M-obj3); `SetTask(132, GetGameTime()+3600)` chỉ chạy khi `GetGameTime` tồn tại | phần thưởng/callback còn lại nguyên văn |
| `bwmanager_chengdu.lua` | **chưa port**: file gốc chỉ `Include` `missions/bw/bwmanager.lua` — hệ lôi đài BW theo đội (`bwhead`, `branch_bwsj`, signup đội/`SubWorldID2Idx`/`OpenMission`) chưa cài; loại trừ tường minh trong test | — |
| `seasonnpc.lua` (Dã Tẩu), `路人_礼官.lua` (Lễ Quan) | giữ nguyên trạng thái loại trừ từ trước ngoài phạm vi lát này (hệ quest daily / menu sự kiện), không sửa | — |

Không cài hàm engine mới: các hàm lát này cần (`GetByte`/`SetByte`, `AddNote`, `GetItemCount`, `Include` tương đối) đã có từ T2-cities/T2-cities-fix.

### Test

- `lua_vm::tests::t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` (mở rộng): bỏ world 11 và 25 khỏi `NOT_YET_COVERED` (còn **15 world**), thêm 11/25 vào `CITIES`; `NOT_YET_PORTED` gồm Dã Tẩu, Lễ Quan (giữ nguyên) và thêm `bwmanager_chengdu.lua` kèm lý do — loại trừ tự fail khi file xuất hiện hoặc không còn NPC tham chiếu. Số liệu trong phạm vi: **376 distinct, 373 chạy được** (trừ 3 đường dẫn loại trừ), mọi script trong phạm vi phải ra hội thoại hoặc shop; quét `Sale(<id>)` bắc cầu Include vẫn chỉ loại trừ `Sale(97)` chết (các shop mới 13/14/15/47/54/55/56 đều có hàng qua `goods.txt`). (Cập nhật sau T2-sects ở cuối file: `NOT_YET_COVERED` còn **8 world**; `CITIES` thêm 13/49/103/115/131/154/183; số trong phạm vi **437 distinct, 431 chạy được** với 6 đường dẫn `NOT_YET_PORTED` — 3 cũ + `trnpc08`, `trnpc09`, `路人_郦秋水`. Cập nhật sau T2-rest ở cuối file: `NOT_YET_COVERED` rỗng; `CITIES` thêm 59/61/62/81/85/86/87/91; số trong phạm vi **463 distinct, 456 chạy được** với 7 đường dẫn `NOT_YET_PORTED` — thêm `twnpc10`. **Cập nhật sau M-talker-allworlds (cuối file):** mọi world nạp được có talker = **39 world, 517 distinct/510 chạy được**, **501** checked dialog/shop, 9 ngoại lệ no-dialog.)
- `listen::tests::hub_chengdu_blacksmith_talks_with_ported_script_over_protocol` (mới, NPC thật world 11 qua `load_npcs_from_real_maps` + `npc_by_script_in`, không tự insert): thợ rèn 铁匠铺老板 nói đúng câu gốc "Có hứng thú đến ta làm đồ đệ không? Có chỗ ăn chỗ ở đàng hoàng!" với 2 option Giao dịch/Nhân tiện ghé qua thôi; chọn đóng → `dlg_close` + `ok choose`, tiền/vị trí/task/túi không đổi; nói lại chọn Giao dịch → `shop 13`, `active_sale == Some(13)`, trạng thái không đổi.
- `listen::tests::hub_tangmen_weapon_seller_talks_with_ported_script_over_protocol` (mới, NPC thật world 25): đệ tử bán binh khí khi nhân vật thuộc phái `唐门` nói đúng câu gốc về Phòng ám khí/hỏa khí với option Giao dịch/Không giao dịch; chọn không → `ok choose` an toàn (không shop/warp/fail, tiền/vị trí không đổi); chọn Giao dịch → `shop 54`, `active_sale == Some(54)`. Test này fail nếu tên phái pinyin `"tangmen"` không được adapt thành `"唐门"`.
- Hồi quy: kỳ vọng test thoại cũ không đổi; chỉ đổi số đếm 308→376 và 306→373 trong test bao phủ (nêu ở trên). `cargo test -q --workspace` xanh (97 + 237 + 16 + 7 + 2 + 1 + 14 + 10 test, 0 fail) trước khi chạy gate.

### Còn lại đã biết

- 3 đường dẫn loại trừ tường minh: Dã Tẩu và Lễ Quan (ngoài phạm vi lát này, chờ hệ quest daily/menu sự kiện) và BW manager Thành Đô (chờ hệ lôi đài BW/mission theo đội). NPC đó vẫn `fail lua` khi nói chuyện như trước.
- Test chỉ bảo đảm `main` với nhân vật mặc định; các nhánh theo task/cấp/phái/vật phẩm và callback sâu (gồm các nhánh nhiệm vụ phụ tuyến đã cắt) chưa được phủ hết. Nhánh danh vọng ở 肖婆婆/采药少女 không mở được cho tới khi engine có `GetRepute`/`AddRepute`/`GetGameTime` thật.

`HANDOFF.md` không sửa: không có câu nào còn nói 17 world hay 11/25 chưa bao phủ. Các câu cũ ở mục T2-cities của file này đã sửa tại chỗ kèm chú thích sau T2-hub. Commit local-only, chưa push.

## T2-hub-fix — vá nhánh nhiệm vụ Tôn Uyển (`Msg2Note`) và option chết `/skill_help`

Verifier FAIL lát T2-hub vì hai điểm ngoài lớp `main` mặc định; lát này chỉ vá đúng hai điểm đó (script Tôn Uyển, script Đường Môn help, test, file này).

### `Msg2Note`: căn cứ C++ gốc và cách đã sửa

- Đối chiếu cây C++ gốc `original-jxonline-minhphung` (cả ba bản `shared/Kernel`, `shared/Core`, `server/LINUX`): **không có đăng ký hay thân hàm `Msg2Note`** (grep không phân biệt hoa thường toàn cây cho 0 kết quả); `data/parity/functions.csv` ghi `Msg2Note` là `engine_missing` (nhóm `chat_ui`), `scripts.csv` ghi script Tôn Uyển là server1-only. Không có thân hàm C++ nào để sao đúng kênh gốc.
- Các hàm họ hàng có trong C++: `Msg2Player` → `LuaMsgToPlayer` (`ScriptFuns.cpp:1261`) → `KPlayerChat::SendSystemInfo(1, nPlayerIndex, MESSAGE_SYSTEM_ANNOUCE_HEAD, ...)` — thông điệp hệ thống gửi riêng cho người chơi đang nói chuyện; phía Rust đây là `cb_msg2player` đẩy vào `outcome.messages`. `AddNote` → `LuaAddNote` (`ScriptFuns.cpp:739`) → `PLAYER_SCRIPTACTION_SYNC` với `UI_NOTEINFO` → client `GDCNI_MISSION_RECORD` (bản ghi nhiệm vụ) — kênh khác hẳn `Msg2Player`; phía Rust `cb_add_note` hiện là no-op phía client.
- Kết luận và lựa chọn: vì không có thân hàm C++ của `Msg2Note` để chốt kênh, và kênh note (`AddNote`) ở Rust chỉ là no-op nên map sang đó sẽ nuốt thông điệp, còn tự chế một callback alias là đoán ngữ nghĩa không có căn cứ C++ — chọn cách (b): bọc tại chỗ gọi duy nhất trong script thành `if Msg2Note then Msg2Note(...) else Msg2Player(...) end`, giữ nguyên văn bản thông điệp; thông điệp đi qua kênh `Msg2Player` sẵn có và quan sát được trong `outcome.messages`. Nếu engine sau này cài `Msg2Note` thật, script tự dùng lại hàm gốc mà không cần sửa.
- Rà soát toàn bộ `data/server/script`: chỉ có đúng **1 chỗ gọi `Msg2Note`** (`西南北区-成都府-路人22孙婉对话.lua:11`, nhánh `GetTask(2) == 10*256+20` hoặc `+30`). Không còn chỗ gọi nào khác.

### Option chết `/skill_help`

- Bỏ option “Tìm hiểu võ nghệ bổn môn/skill_help” khỏi cả hai lời `Say` trong `唐门帮助npc.lua` (mục nhánh xuất sư `70*256` và mục nhánh giữa), giảm số đếm option 6 → 5 cho khớp. Lý do: `script/global/map_helper.lua` của repo đã lược hàm `skill_help` ở T2-cities (cần `GetLastFactionNumber` chưa cài); không port hàm đó trong lát này — đây là cắt tối thiểu có ghi nhận như các helper T2-cities đã làm.
- Kiểm lại mọi lời `Say` còn lại trong file: các option còn lại (`org`/`member`/`config`/`task1`/`task3`/`map_help` và các submenu `o*`/`m*`/`c*`/`v*`) đều trỏ hàm có thật trong file hoặc `map_helper`; số đếm khớp danh sách option; không còn option nào trỏ hàm thiếu.

### Test

- `sun_wan_tangmen_entry_branch_sends_hint_and_advances_task` (mới): dựng nhân vật với task 2 = `10*256+20` và `10*256+30`, chạy `main` thật của Tôn Uyển qua engine → không còn fail Lua, ra `Talk` 5 trang, task tiến lên `10*256+40`, và đúng 1 thông điệp gợi ý nhẫn Mã Não/Ma Vũ Châm trong `outcome.messages` (kênh `Msg2Player` đã chọn); nhánh mặc định giữ nguyên kỳ vọng cũ (`Talk` 1 trang “Lạc Phách Tử Đệ…”, không message, task không đổi).
- `tangmen_help_main_offers_no_dead_skill_help_option` (mới): task 2 = `70*256` và `20*256` → `main` của Đường Môn help ra đúng 5 option `[org, member, config, task3, map_help]`, không còn `skill_help`; chọn callback còn lại `org` trả Ok với `Say` 4 option.
- Hồi quy: test bao phủ 376 distinct/373 chạy được và 2 test giao thức hub (thợ rèn Thành Đô qua script thật, đệ tử bán binh khí Đường Môn) xanh nguyên văn; `cargo test -q --workspace` xanh; gate `~/harness/gates/verify.sh .` chạy riêng trước commit.

Commit local-only, chưa push.

## M-item-use — uống thuốc qua lệnh `use <uid>` (genre medicine), khép vòng mua→dùng

### Đối chiếu gốc trước khi sửa

- Dữ liệu `data/server/settings/item/potion.txt` (25 dòng thuốc): cột `药品属性N/属性N数值/属性N时间` cho tối đa 5 cặp, nhưng engine gốc chỉ nạp **2 cặp đầu**: `KBPT_Medicine::LoadRecord` (`KBasPropTbl.CPP:875-910`) khai đúng `m_aryAttrib[2]`; `KItem::operator=(KBASICPROP_MEDICINE&)` (`KItem.cpp:484-511`) chép 2 cặp đó thành `m_aryBaseAttrib[0..2]` với `nValue[0]=数值`, `nValue[1]=时间`. 25 dòng thuốc thật chỉ có tối đa 2 cặp có giá trị nên không mất dữ liệu.
- Đường dùng: `KPlayer::EatItem` → `KItemList::EatMecidine(nPlace,nX,nY)` → `EatMecidine(nIdx)` (`KItemList.cpp:1041-1082`): genre `item_medicine` thì `ApplyMagicAttribToNPC(&Npc, 3)` rồi **luôn** `Remove(nIdx)` + `ItemSet.Remove(nIdx)` trên server (trừ đúng 1 vật phẩm; cột `是否叠放` cả 25 dòng đều 0 nên mỗi chai là một item riêng, không có chồng số lượng ở tầng item). Đang ngồi (`do_sit`) thì đứng dậy. **Không có** kiểm máu đầy hay kiểm chết ở đường này (kiểm fight-mode chỉ có ở nhánh `item_townportal`).
- Mã thuộc tính theo `KMagicAttrib.h` (đếm từ `magic_skill_begin=0`): **153 = `magic_lifepotion_v`**, **154 = `magic_manapotion_v`**, **95 = `magic_stamina_v`**, **109 = `magic_poisondamagereduce_v`** — đúng 4 mã xuất hiện trong `potion.txt`.
- Hồi HP/MP **không cộng thẳng tức thì**: `KNpcAttribModify::LifePotionV` (`KNpcAttribModify.cpp:803-820`) đặt `m_LifeState`: thời gian = `max(thời gian còn lại, thời gian mới)`, tốc độ = trung bình gia quyền `(rate cũ×thời gian cũ + rate mới×thời gian mới) / thời gian tổng` (chia nguyên). `KNpc::ProcessState` (`KNpc.cpp:834-845`, `GAME_UPDATE_TIME=10`): mỗi frame trừ 1 thời gian, khi thời gian còn lại chia hết 10 thì `m_CurrentLife += rate` rồi cap ở `m_CurrentLifeMax`; MANA tương tự (`:847-858`). Tổng hồi trọn một liều = `rate × time/10` (mọi `time` trong dữ liệu đều là bội của 10). Ví dụ 金创药（中） (shop 39, template 561): 25/100 → tổng 250 HP trong 10 nhịp 10-frame. Văn mô tả “恢复9999点” của vài thuốc là chữ mô tả, không phải số liệu (九转还魂丹 trong cột là 500/100 → tổng 5000).
- Stamina (95): `StaminaV` cộng thẳng `nValue[0]` tức thì (`KNpcAttribModify.cpp:676-681`). Giải độc (109): `PoisonDamageReduceV` (`:596-605`) trừ `m_PoisonState.nValue[0]` (damage mỗi nhịp độc), ≤ 0 thì xoá trạng thái độc.
- Chết: `ClearNormalState` (`KNpc.cpp:5670-5686`) xoá cả `m_LifeState`/`m_ManaState`/`m_PoisonState`; không có bằng chứng gốc nào cho phép hồi sinh bằng thuốc hay từ chối uống thuốc khi chết ở tầng server — lát này giữ đúng: không từ chối (không có fail reason gốc cho việc này), nhưng nhịp hồi không cộng máu khi `life <= 0` và hồi sinh xoá trạng thái hồi đang chờ.

### Đã cài (phía server, `use` trong `listen.rs`)

- `item.rs`: `ItemTemplate` thêm `medicine: [(attr, value, time); 2]` nạp từ 3 cột của cặp 1–2 trong `potion.txt` (các template khác mặc định `(0,0,0)`); `ItemCatalog::medicine_attribs(item)` suy template bằng khớp 5 trường như `item_genre` và chỉ trả về khi genre == 1 — item giả mạo/không khớp template (kể cả thuốc giả tên) vẫn `fail not_usable`. Không đổi schema DB (thuốc trong túi đã lưu đủ trường từ M-shop-goods; `ItemTemplate` không nằm trong DB).
- `player.rs`: `PotionOverTime { rate, remaining }` mô phỏng `m_LifeState`/`m_ManaState` gồm `apply` (pha trộn đúng công thức `LifePotionV`) và `take_chunk` (mỗi nhịp 10 frame); hai trường `life_potion`/`mana_potion` trên `CharacterStats` chạy mỗi 10 frame ở vòng lặp server, cap ở max, chết thì xoá (từ M-tick-order tách thành `tick_potion_over_time` chạy **sau** nhịp độc trong cùng frame — xem mục M-tick-order cuối file). Trạng thái này không lưu DB — đúng như gốc (không có dòng lưu `m_LifeState` nào trong đường save; relog khi liều chưa hồi xong thì phần chờ mất, HP đã hồi và túi đã trừ vẫn giữ qua `commit_change`).
- `listen.rs` lệnh `use`: sau nhánh 土地符 cũ (giữ nguyên từng dòng), thêm nhánh medicine trước `fail not_usable`: áp từng thuộc tính (153/154 → pha vào state hồi; 95 → stamina cộng thẳng có cap; 109 → trừ `damage` độc của `Role.poison`, ≤ 0 thì xoá độc — trạng thái độc runtime có sẵn trong `combat.rs`), trừ đúng 1 mục khỏi túi (thuốc mua từng chai một mục một uid nên “stack n chai dùng 1 lần còn n−1” thể hiện bằng số mục trong túi), đang ngồi thì đứng dậy, `commit_change` như đường cũ (lưu lỗi → hoàn nguyên cả túi, độc, stamina và state hồi, trả `fail save_failed`), trả `msg` + `stat` + `inv` + `ok use <uid>`. Dùng khi đầy HP/MP **không bị từ chối** — đúng gốc: liều vẫn trừ khỏi túi, các nhịp hồi cap ở max và phần vượt bị phí.
- `combat.rs`: `revive_role` xoá state hồi đang chờ (ứng với `ClearNormalState` ở gốc).
- Client (`bins/client/src/inv_ui.rs`): 月饼 là thuốc thật trong `potion.txt` (genre 1, detail 3, level 3; thuộc tính 153:100/100 và 154:100/100) nên sửa tối thiểu `bag_click_equips` để icon `\spr\item\special\月饼.spr` đi đường `use` thay vì `equip` (trước đây server chặn `invalid_slot`); test cũ cập nhật kỳ vọng tương ứng.

### Ca biên đã chốt/chưa cài

- Đã cài đủ 4 loại thuộc tính có trong dữ liệu: hồi HP (153), hồi MP (154), hồi stamina tức thì (95, 三花散/全果丸), giải độc (109, 5 mức 青牛解毒散…龙延化毒丹). Mã thuộc tính khác (nếu có trong dữ liệu tương lai) bị bỏ qua đúng như `ProcessFunc` null ở gốc, nhưng thuốc vẫn bị trừ 1 đơn vị như `EatMecidine` gốc.
- Chưa cài (backlog, không tự chế): cặp thuộc tính 3–5 trong `potion.txt` — engine gốc nạp tối đa 2 cặp và dữ liệu hiện tại không có dòng nào dùng cặp 3 trở đi; state hồi đang chờ không bền qua relog giữa chừng (đúng hành vi gốc, xem trên); không có đường nhận thuốc ngoài shop (rơi/nhiệm vụ) trong lát này.

### Test

- `item::tests::potion_templates_carry_the_real_attrib_columns`: cột thật của các thuốc tiêu biểu (金创药（小/中）, 凝神丹（中）, 承仙蜜（小） hai cặp, 三花散, 月饼, 全果丸, 青牛解毒散, 龙延化毒丹） nạp đúng; `medicine_attribs` chỉ trả cho thuốc.
- `player::tests::potion_over_time_blends_like_life_potion_v`: pha trộn `LifePotionV` (25/100 uống chồng 10/200 → rate 21 trong 200 frame, tổng 420).
- `listen::tests::use_life_medicine_heals_over_time_caps_and_survives_relog`: HP 750/1000 uống 金创药（中） → `ok use`, trừ 1 chai, chưa hồi tức thì; 5 nhịp → 875; 10 nhịp → 1000; uống chai thứ hai khi đầy vẫn `ok` (không từ chối, không vượt max); logout + relog → HP/túi giữ nguyên.
- `listen::tests::use_dual_stamina_and_antidote_medicines_apply_their_attribs`: 承仙蜜（小） hồi 800→900 HP và 400→460 MP sau 10 nhịp; 三花散 cộng stamina 80→100 tức thì; 青牛解毒散 trừ độc 7→5, 龙延化毒丹 xoá độc.
- `listen::tests::use_medicine_entries_consumed_one_at_a_time_and_non_medicine_still_rejected`: 3 chai cùng loại dùng lần lượt còn 2/1/0 mục; trang bị, questkey và thuốc giả (sửa tên) vẫn `fail not_usable`, túi không đổi.
- `listen::tests::use_medicine_rolls_back_when_save_fails`: lưu lỗi → `fail save_failed`, túi/HP/state hồi hoàn nguyên; lưu ổn → uống thành công.
- `listen::tests::use_medicine_on_dead_character_is_consumed_but_never_heals`: chết (HP 0) uống vẫn trừ chai như gốc không từ chối, nhưng không nhịp hồi nào cộng máu và state bị xoá.
- Hồi quy: toàn bộ test `use` 土地符 cũ (`use_town_portal_*`, `use_rejects_unusable_missing_and_peaceful_cases_*`) và `equip_rejects_real_potions_*` xanh nguyên văn; `cargo test -q --workspace`; gate `~/harness/gates/verify.sh .` chạy riêng trước commit.

Commit local-only, chưa push.

## M-tick-order — độc xử lý trước chunk hồi thuốc trong cùng nhịp (đóng CHECK của verifier M-item-use)

### Thứ tự gốc đã đối chiếu (`KNpc::ProcessState`, `original-jxonline-minhphung/shared/Core/Src/KNpc.cpp:612`, khối `m_LoopFrames % GAME_UPDATE_TIME == 0`)

Trong cùng một khối nhịp 10 frame, thứ tự gốc là:

1. `do_sit` hồi HP/MP 0.3% (`:623-641`), rồi `m_CurrentLifeReplenish`/`m_CurrentManaReplenish` cộng thẳng có cap (`:643-649`), rồi stamina (`:651-656`) — **trước** độc.
2. Aura broadcast, giảm timer giáp (`:726-780`).
3. `m_PoisonState`: trừ thời gian, khi `nTime % nValue[1] == 0` thì `CalcDamage(... damage_poison ...)` (`:783-794`); sau đó Freeze/Burn (cũng gây sát thương), Confuse, Stun (`:796-831`).
4. `m_LifeState` (thuốc hồi HP): trừ thời gian, mỗi `GAME_UPDATE_TIME` cộng `nValue[0]` có cap (`:834-845`); `m_ManaState` tương tự (`:847-858`); rồi Drunk (`:860-863`).

Tức là: hồi tự nhiên/ngồi/stamina **trước** độc, nhưng chunk thuốc hồi theo thời gian (LifeState/ManaState) **sau** độc. Độc đủ chí tử trong nhịp đó giết trước khi chunk thuốc cộng.

### Rust trước khi sửa

Vòng lặp server (`listen.rs`): `now % 10 == 0` gọi `tick_update` (chunk thuốc `life_potion`/`mana_potion` **trước**, rồi stamina, rồi hồi do ngồi) → `now % 20 == 0` gọi `tick_regen` (hồi tự nhiên) → `tick_world_npcs` → `combat::tick_npcs` tick độc người chơi trước mọi việc NPC (`tick_role_poison`, `combat.rs:1128`). Khi nhịp hồi thuốc (10) trùng nhịp độc đúng hẹn, Rust hồi trước rồi trừ độc — lệch gốc ở hai biên: độc chí tử bị chunk cứu sống, và HP gần cap thì chunk bị cap phí rồi mới bị trừ độc (kết quả thấp hơn gốc).

### Đã sửa (tối thiểu, không đổi công thức/nhịp)

- `player.rs`: tách phần chunk thuốc khỏi `tick_update` thành `tick_potion_over_time` (`player.rs:945`) — giữ nguyên y hệt logic (chết thì xoá cả hai state, cộng chunk có cap ở max). `tick_update` (`player.rs:913`) chỉ còn stamina + hồi do ngồi, vẫn gọi ở `listen.rs:412` mỗi 10 frame **trước** độc như gốc (ngồi/stamina trước độc theo `:623-656`).
- `listen.rs`: `tick_world_npcs` (`listen.rs:454`) sau khi `tick_npcs` chạy xong (trong đó độc người chơi tick đầu tiên) thì, nếu `now % 10 == 0`, gọi `tick_potion_over_time` cho mọi role và đặt `stat_dirty` — đúng vị trí LifeState/ManaState sau PoisonState, cùng nhịp 10 frame cũ. Việc NPC khác (`tick_npcs`) giữ nguyên thứ tự và không bị hoán đổi; `tick_regen` (20 frame) giữ nguyên vị trí trước độc như `Replenish` gốc.
- Không hoán cả khối `tick_update` xuống sau `tick_world_npcs` vì sẽ kéo hồi do ngồi và stamina xuống sau độc — trái thứ tự gốc `:623-656`. Tách riêng chunk thuốc là điểm chạm sạch duy nhất.

### Test

- `listen::tests::poison_resolves_before_potion_chunk_on_coinciding_tick`: ba role cùng có `PotionOverTime{rate:25, remaining:100}` và độc `damage 20, interval 10` đúng hẹn ở frame 1000 (`now % 10 == 0`), gọi đúng đường `tick_world_npcs`:
  - chí tử: HP 10 → độc trừ 20 trước → chết/hồi sinh (`pending_warp` có, HP = max, độc và state thuốc bị xoá) — chunk 25 không cứu; đã kiểm fail-before: đảo tạm chunk lên trước độc thì test fail đúng assertion này.
  - đối chứng không chạm cap/chết: HP 500 → 500 − 20 + 25 = 505, `remaining` 90.
  - chạm cap: HP 990/1000 → 990 − 20 + 25 = 995 (thứ tự cũ cho 980 vì chunk bị cap phí trước).
- Hồi quy xanh nguyên văn: `potion_over_time_blends_like_life_potion_v`, `use_life_medicine_heals_over_time_caps_and_survives_relog`, `use_dual_stamina_and_antidote_medicines_apply_their_attribs`, `use_medicine_*` (3 test), `stamina_drains_on_run_and_forces_walk_at_zero`, nhóm `poison` (8 test cũ + test mới), `equip_rejects_real_potions_*`. Helper test `tick_potions` gọi thêm `tick_potion_over_time` để mô phỏng nhịp server mới (không đổi kỳ vọng nào).

Commit local-only, chưa push.

## M-songjin — nạp world 44 (宋金战场 / Tống Kim) và nối đường vào qua NPC 主管

### Kiểm kê trước khi nạp (repo + Client_VLTK + server1 chỉ đọc)

- Số world trong script gốc là **MapList id**, không phải slot WorldSet: engine khoá `loaded_worlds` theo `slot.id` (MapList id), và mọi `NewWorld(44, …)` trong header/trap đều trỏ MapList `44=中原北区\宋金战场`. WorldSet cũ có slot index 44 = MapList 101 (Đạo Hương) nhưng **không slot nào trỏ tới 44** → `NewWorld(44)` bị từ chối "Bản đồ 44 chưa được tải", `GameOver` chỉ reset camp/revive/fight được (test M-mgr3 phải nạp giả world 44).
- Header thật (repo `data/server/宋金战场头文件.lua`): `GameOver` Kim `SetRevPos(100,45)` + `NewWorld(44,1585,3215)`, Tống `SetRevPos(78,33)` + `NewWorld(44,886,4499)`; `SJ_JoinS` `SetPos(31168/32,133472/32)` + `SetRevPos(44,49)`, `SJ_JoinJ` `SetPos(47584/32,106880/32)` + `SetRevPos(44,50)`. `RevivePos.ini`: có `[78] 33=` và `[100] 45=`, **không có section `[44]`**.
- Lối vào trong dữ liệu gốc: trap `襄阳to宋金战场` (từ world 78) → `NewWorld(44,886,4499)`; trap `汴京to宋金战场` (từ world 37, đã nạp) → `NewWorld(44,1585,3215)` — cả hai script đã có trong repo. NPC mở signup nằm **trong** world 44: Region_S gốc có đúng 1 instance mỗi chủ quản, script nhúng là `\script\missions\宋金战场PK战\宋金战场宋方主管Npc.lua` (template 62, `(28501,143490)`) và `…金方主管Npc.lua` (template 61, `(50351,103210)`).
- Định dạng nạp của engine (đối chiếu T2-2e/M2.1): `WorldSet` slot → MapList folder → `.wor` rect (boot "loaded") → `load_map` đọc `v_<y>/<x>_Region_S.dat` (npc/obj/obstacle/trap) và bắt buộc `playable_spawn` đi được mới vào `loaded_worlds`. Client dùng `.wor` + `Region_C` riêng.
- Mở mission theo gốc: script hẹn giờ `定时任务触发.lua` (chỉ có ở server1) đặt `SubWorld=SubWorldID2Idx(44)` rồi `OpenMission(1)`. (Lịch sử trước M-songjin3: engine repo chưa có scheduler toàn cục/`SubWorldID2Idx`/`OpenMission` nên script này chưa port; **trạng thái hiện tại:** đã port scheduler + script + API ở M-songjin3, xem mục M-songjin3 cuối file.)

### Dữ liệu đã nạp (trích bằng tool `sj-ext` ngoài repo dựa trên `jx-pak`, quét toàn lưới rect; chỉ đọc nguồn)

| Nhóm | Nguồn | Đích | File | Dung lượng |
|---|---|---|---|---|
| Server `.wor` | `server clone/server1/pak/maps.pak` (`rect=52,97,106,143`, `event=null`) | `data/server/maps/中原北区/宋金战场.wor` | 1 | 300 B |
| Server Region_S | cùng pak, rect 55×47=2585 ô, pak có 1177 ô (quét rộng 30..140×80..165: 0 ô ngoài rect) | `data/server/maps/中原北区/宋金战场/v_<y>/NNN_Region_S.dat` | 1177 | 2.560.215 B |
| Client `.wor` | `Client_VLTK/data/maps.pak` (cùng rect, `event=宋金大营`) | `data/client/maps/中原北区/宋金战场.wor` | 1 | 304 B |
| Client Region_C | cùng pak, pak có 1273 ô trong rect (quét rộng: 0 ngoài rect) | `data/client/maps/中原北区/宋金战场/v_<y>/NNN_Region_C.dat` | 1273 | 10.042.769 B |
| Client sprite | `pak-export ground` trên đúng cây Region_C này: 143 tên, 142 có trong pak (thiếu `\system\spr\RegionTileDefault.spr` như các lát trước) | `data/client/游戏资源/...` | **26 mới** (28 đã có giống hệt; 88 đã có khác nội dung → giữ bản repo, không ghi đè) | 5.446.690 B |
| **Tổng mới** | | | **2478 file** | **15.049.778 B** |

- Minimap `宋金战场24.jpg` đã có sẵn trong repo (`data/client/maps/中原北区/`), không thêm. Tên file trong repo đệm 3 số như pak gốc (`055_Region_S.dat`).
- Region_S gốc chứa 899 NPC: lính Tống 382 (`宋兵死亡.lua`), lính Kim 413 (`金兵死亡.lua`), không script 96, chủ quản 2, quân y 4, đại tướng 2; 6 obj Box/Prop (路标×2, kho quân doanh×4) với 4 script.

### WorldSet

- `data/server/maps/WorldSet.ini`: thêm `World60=44` ngay sau `World59=37`, `Count` 60→61 (diff đúng 2 dòng + 1 dòng thêm, CRLF giữ nguyên). Không sửa dòng MapList nào (dòng `44=` đã đúng trong cả hai file server/client).

### Script port từ server1 (14 file, chuyển mã theo từng đoạn, UTF-8+BOM)

- Nhóm `missions/宋金战场pk战/` (điểm vào + hiện thân thật trong Region_S): `宋金战场宋方主管npc.lua`, `宋金战场金方主管npc.lua`, `宋兵死亡.lua`, `金兵死亡.lua`, `宋军军医.lua`, `宋军后方军医.lua`, `金军军医.lua`, `金军后方军医.lua`, `宋方大将死亡.lua`, `金方大将死亡.lua`.
- Nhóm obj `中原北区/宋金战场/obj/`: `宋金战场-路标1.lua`, `宋金战场-路标2.lua`, `jin-chuwuxiang.lua`, `song-chuwuxiang.lua`.
- Cách chuyển mã: đoạn ngoài dấu `"…"` (comment + code) giải GBK; đoạn trong dấu `"…"` (chuỗi thoại Việt của server1) là **TCVN5712-1** từng byte (giải cp1258/GBK sẽ rác — đã kiểm chứng bằng câu thoại mẫu chuyển đúng tuyệt đối). Dòng `Include("\\script\\missions\\宋金战场PK战\\宋金战场头文件.lua")` đổi thành `Include("宋金战场头文件.lua")` đúng mẫu 3 script mission hiện có trong repo (header nằm ở gốc `data/server`). Logic/phe/điểm đến giữ nguyên server1; không tự chế. Các script này tương thích header repo hiện tại (`CheckLastBattle`/`SJ_JoinS`/`SJ_JoinJ`/`MS_SIGN_MONEY` đều có).

### Engine: 3 API gốc còn thiếu do world thật phơi bày (lua_vm, tối thiểu)

- `OpenMission(mission_id)`: tạo mission ở world của caller rồi chạy hook `InitMission` (đối xứng `CloseMission→EndMission` đã đóng ở M-mgr3). Trước lát này `InitMission` không có đường gọi nào ở đường production (chỉ test gọi trực tiếp) nên không script nào mở được mission 1 qua engine thật.
- `PIdx2MSDIdx(mission_id, player_index)` + `MissionState::player_data_index`: tra data-index ngược từ player index (bản ghi alive đầu tiên khớp) — chủ quản `main()` dùng để kiểm thành viên/nhóm.
- `GetCurCamp` + `TargetView.cur_camp`: quân y/kho quân doanh/`掌柜对话` (world đã nạp từ trước) đều gọi `GetCurCamp()` mà engine chưa đăng ký (nil-call). Trả `stats.cur_camp` của caller/target như `GetCamp` trả `camp`.

### Boot trước/sau (đọc từ boot thật)

- Trước: `worlds 60 listed, 56 loaded`, playable 55 map, `20664 cells, 22819 npcs` (tính từ log sau khi trừ world 44).
- Sau: `worlds 61 listed, 57 loaded`; dòng `ok world 44 slot 60 2585 regions indoor=false 中原北区\宋金战场`; nạp `world 44 1177 cells 899 npcs`; tổng `loaded 56 maps, 21841 cells, 23718 npcs`; `lua files 1185` (+14 script mới). World 100 vẫn là ngoại lệ no-playable-spawn cũ.

### Test chứng minh (a) boot/load, (b) vào mission, (c) đóng mission, (d) hồi quy

- (a) `boots_the_gameserver_tree`: 61 slot/57 loaded + khẳng định slot 60/id 44 `Loaded`. `region::songjin_world44_…`: `.wor` rect 2585 ô indoor=false; `load_map` đúng 1177 cells/899 NPC (382+413 lính, chủ quản đúng template/toạ độ/kind=3); 4 ô đích (GameOver Tống/Kim + 2 `SetPos` của `SJ_Join*`) đều có grid và đi được (kỳ vọng suy từ dữ liệu pak, không hardcode ngoài các hằng số này).
- (b) `lua_vm::songjin_open_mission_and_signup_heads_join_by_camp_on_real_scripts`: `OpenMission(1)` ở world 44 → mission xuất hiện, `MS_STATE=1`, timer 4 armed; chủ quản Tống `main→Yes`: `warped=(44,31168,133472)`, camp 1, rev `(44,49)`, task 231=1, trả 3000, `PIdx2MSDIdx→1:1`; chủ quản Kim: `warped=(44,47584,106880)`, camp 2, rev `(44,50)`, `3:2`; tổng nhóm 2/1 (Tống bị cộng hai lần do chủ quản + header cùng `AddMSPlayer` — hành vi nguyên gốc server1, giữ nguyên).
- (b) giao thức: `listen::songjin_signup_…_over_protocol_…`: instance NPC thật từ Region_S (tìm theo script trong world 44), đặt nhân vật cạnh chủ quản, `talk` thấy option "Ta tham gia", `choose 0` → đúng một dòng `warp 44 …` theo phe, vị trí/camp/rev/cash đã commit, membership 2/1, bộ đếm signup (missionV 5/6) =1/1; tick tới deadline timer 4 → `ReportMemberState` gửi "2, 1" vào `pending_msgs`, mission vẫn mở.
- (c) `listen::songjin_close_mission_…` (M-mgr3): bỏ nạp giả, nạp world 44 thật (1177 cells) — **giữ nguyên mọi kỳ vọng** (3 đường đóng: timer mission/script role/timer role; camp/rev `(78,33)`/`(100,45)`, tasktemp 200=0, logout_rv/fight=0, vị trí + DB, đúng một `warp` mang tới session, outsider không đổi).
- (d) Hồi quy: sweep `t2_cities_loaded_world_talker_scripts…` (world 44 trước đây báo thiếu 8 script → đã port đủ; `GetCurCamp` vá thêm), sweep `obj4_…` (instances 280→286, scripts 170→174 do +6 obj/4 script mới của world 44), toàn bộ test mission cũ (M-mgr/M-mgr3), minimap thêm ca `44 → Tống Kim`. Fail-before: tạm khôi phục `WorldSet.ini` về HEAD (60 slot) thì 4 test (boot/region/close/signup-giao-thức) đều rớt đúng assertion slot; khôi phục nguyên vẹn (`cmp` khớp) thì xanh.

### Giới hạn còn lại (backlog tường minh)

- **Lịch tự mở mission (đã đóng ở M-songjin3):** trước đây `定时任务触发.lua` cần scheduler toàn cục + `SubWorldID2Idx`/`SubWorld`/`SetGlbValue` (engine chưa có cả ba). Nay đã port scheduler `settings/systemtimetask.txt` + script `定时任务触发.lua` + API `SubWorldID2Idx`/`GetGlbValue`/`SetGlbValue`/`RunMission`, mở trận 20:00 hằng ngày và đóng qua timer 4/5 → `CloseMission`/`GameOver`; xem mục M-songjin3 cuối file.
- World 78 (襄阳) đã có slot từ trước, không phải “chưa nạp”: `data/server/maps/WorldSet.ini:31` (`World26=78`), MapList `78=中原南区\襄阳\襄阳`, `.wor` và 701 file `Region_S` có sẵn trong repo; boot hiện tại (61 listed/57 loaded) và bản trước commit (60/56) đều đã nạp world 78. Vì vậy trap `襄阳to宋金战场` (world 78 → `NewWorld(44,886,4499)`) và trap `宋金战场to襄阳` (world 44 → `NewWorld(78,1768,3098)`) đều đi được trong game tới đích đã nạp; phía Kim qua trap `汴京→宋金战场` (world 37 đã nạp) đích 44 nay cũng đã nạp thật.
- RevivePos `[44]`: **đã đóng ở M-songjin2** — port đúng byte `[44]` từ server1 (`49=28352,143968`, `50=50720,102880`) vào `data/server/settings/RevivePos.ini`. Trước lát M-songjin2, file này không có section `[44]`, nên chết trong world 44 với rev `(44,49/50)` rơi về fallback spawn của engine (`resolve_revive_target`); nay cả chết lẫn 土地符 đều về đúng điểm trại hai phe (test phủ đủ 2×2 ở M-songjin2-fix).
- Khi lính chết: script đã port nhưng `GetPMParam/SetPMParam` chưa có (lỗi ở đoạn cuối, sau khi đã đếm `MS_*_NPCDEATH`), `WinBonus`/`Msg2MSGroup` chưa có (đại tướng chết chưa trao thưởng/đóng trận bằng chiến thắng); trận vẫn đóng được qua timer (`CloseMission`/`GameOver`). **Trạng thái hiện tại (sửa ở M-songjin2):** đính chính — `宋兵死亡.lua`/`金兵死亡.lua` không gọi `GetPMParam/SetPMParam` (chỉ `GetMissionV/SetMissionV/GetTask/SetTask`); `GetPMParam/SetPMParam` chỉ có ở `主角死亡*.lua` server1 chưa port (backlog). `Msg2MSGroup`, `AddGlobalCountNews`, `AddLeadExp`, `AddRepute`, `WinBonus` đã hoạt động; đại tướng chết đóng mission và trao thưởng đúng phe. (M-songjin3: lịch tự mở/đóng mission theo giờ đã có — `systemtimetask.txt` + `定时任务触发.lua` + `SubWorldID2Idx`/`SetGlbValue`/`GetGlbValue`/`RunMission`, xem mục M-songjin3 cuối file.)
- Script cái chết của người chơi (`主角死亡*.lua` ở server1, dùng `SetDeathScript` của header mới) không port vì header repo không dùng cơ chế này. **Cập nhật M-songjin4:** đã port cả 2 script + cài `SetDeathScript`/`NpcIdx2PIdx`/hook chết trước revive + khôi phục 4 dòng `SetDeathScript` trong header repo; xem mục M-songjin4 cuối file.
- Chưa kiểm chứng bằng client đồ hoạ cho world 44 trong lát này (đã có Region_C + sprite + minimap + nhãn "Tống Kim"; phần sprite thiếu `\system\spr\RegionTileDefault.spr` như mọi lát nạp map trước).

## M-songjin-fix — chặn OpenMission trùng và sửa trạng thái world 78

- `bins/gameserver/src/lua_vm.rs` `cb_open_mission`: sau khi lấy world, nếu `MissionState::contains_mission(world, mission_id)` đã có thì return ngay trước `mission_mut`/`run_mission_function("InitMission")`. Căn cứ `original-jxonline-minhphung/shared/Core/Src/ScriptFuns.cpp:3875-3915` (`LuaInitMission`, đăng ký là `OpenMission` ở `:5140`): mission đã tồn tại → `GetData` trả khác null → `_ASSERT(0); return 0;`, không `Add`/`Clear`/reset và không `ExecuteScript(..., "InitMission", ...)`; hook `InitMission` chỉ được gọi từ đúng hàm này (`:3909`), không có đường engine thứ hai gọi riêng, nên một guard ở `OpenMission` đủ cho cả đường trực tiếp lẫn hook.
- Test `lua_vm::tests::open_mission_twice_keeps_state_and_skips_init_again`: fixture thật header + 3 script mission; lần `OpenMission(1)` đầu trên mission chưa tồn tại tạo mission 44/1, chạy `InitMission` (MS_STATE=1, MS_KEY>0, timer 4 `(360,460)`, `Msg2Player`); đặt tay state 1=77, key=12345, timer 4 `(999,1499)` rồi gọi `OpenMission(1)` lần hai → mission còn, các giá trị/timer đặt tay nguyên vẹn, không có message `InitMission` lần hai. Fail-before: bỏ guard thì rớt đúng assertion “duplicate OpenMission does not reset state”. Hồi quy ca mission chưa tồn tại: chính lần open đầu trong test này và `songjin_open_mission_and_signup_heads_join_by_camp_on_real_scripts` xanh.
- `BAO_CAO.md:3346`: sửa câu sai “World 78 chưa có slot/chưa nạp ở lát nào” → `WorldSet.ini:31` có `World26=78`, MapList `78=中原南区\襄阳\襄阳`, `.wor` + 701 `Region_S` có sẵn; boot 61/57 và bản trước commit 60/56 đều đã nạp 78; trap `襄阳↔宋金战场` đi được. Rà `HANDOFF.md` (78/襄阳/宋金) không còn câu sai trạng thái này.

## M-songjin2 — trận Tống Kim: đếm lính chết, thưởng đại tướng, hồi sinh tại [44]

### Kiểm kê hàm trước khi sửa (14 script port + header repo `宋金战场头文件.lua`)

Nguồn: grep `data/server/script/missions/宋金战场pk战/` (10 file port + 3 trigger cũ), `data/server/script/中原北区/宋金战场/obj/` (4 file), `data/server/宋金战场头文件.lua`; đối chiếu `data/parity/functions.csv` và bảng đăng ký thật trong `bins/gameserver/src/lua_vm.rs`.

| Hàm | Nơi gọi trong 14 script / header repo | functions.csv | Trước M-songjin2 | Phân loại | Sau M-songjin2 |
|---|---|---|---|---|---|
| `GetMissionV`/`SetMissionV` | `宋兵死亡.lua:15-16`, `金兵死亡.lua:16-17`, header, `pk大战.lua` | engine_missing (cũ) | đã đăng ký | vận hành trận | giữ nguyên |
| `GetTask`/`SetTask` | `宋兵死亡.lua:10-11`, `金兵死亡.lua:10-11`, `宋方大将死亡.lua:14`, header | registered | đã đăng ký | vận hành trận | giữ nguyên |
| `GetNextPlayer`/`GetMSIdxGroup`/`GetMSPlayerCount` | header `GameOver`, `CheckLastBattle`; NPC 主管 `main` | registered | đã đăng ký | vận hành trận | giữ nguyên |
| `AddMSPlayer`/`PIdx2MSDIdx` | header `SJ_JoinS/J`, NPC 主管 `main/Yes` | registered | đã đăng ký (M-mgr/M-songjin) | vận hành trận | giữ nguyên |
| `Msg2MSAll` | header `SJ_JoinS/J`, `pk大战.lua:OnLeave`, 2 script đại tướng | registered | đã đăng ký | vận hành trận | giữ nguyên, bổ sung snapshot người nhận tại thời điểm gọi để tin gửi trước `CloseMission` không rơi |
| `Msg2MSGroup` | `宋方大将死亡.lua:25`, `金方大将死亡.lua:26` | `:376` engine_missing | **nil-call** | vận hành trận (thưởng/đại tướng) | **mới** `cb_msg2ms_group` |
| `WinBonus` | `宋方大将死亡.lua:26`, `金方大将死亡.lua:27` | `:768` script_defined | **nil-call** (header repo bị cắt hàm ở M-mgr, `BAO_CAO.md` M-mgr dòng “Cắt cả hàm: WinBonus”) | vận hành trận (thưởng đại tướng) | **mới** callback engine `cb_win_bonus` đúng ngữ nghĩa server1 header; nếu sau này header được trả lại `function WinBonus` thì định nghĩa Lua sẽ ghi đè global như `GameOver` |
| `AddGlobalCountNews` | `宋方大将死亡.lua:30`, `金方大将死亡.lua:31` | `:133` engine_missing | **nil-call** | vận hành trận | **mới** `cb_add_global_count_news`, phát toàn server (`ScriptOutcome::global_news`) |
| `AddLeadExp` | thân `WinBonus` server1 header dòng 151, 213 (gián tiếp qua `WinBonus`) | `:385` engine_missing | **nil-call** | vận hành trận (thưởng) | **mới** `cb_add_lead_exp`, lưu `lead_exp`/`lead_level` (schema v6) |
| `AddRepute` | thân `WinBonus` server1 header dòng 152, 199, 212 | `:110` engine_missing | **nil-call** | vận hành trận (thưởng) | **mới** `cb_add_repute`, lưu `repute` (schema v6) |
| `GetCurCamp`/`SetCurCamp`/`GetCamp`/`GetName`/`GetLevel`/`GetSex`/`GetTask`/`GetPos`… | 4 script quân y, 4 obj kho, header, NPC 主管 | registered/engine_missing cũ | đã đăng ký | vận hành trận | giữ nguyên (riêng `GetTask`/`GetSex` cho đích trong `WinBonus` đọc snapshot `TargetView`) |
| `GetName`/`SetLogoutRV`/`SetTaskTemp`/`SetRevPos`/`SetFightState`/`NewWorld`/`SetPos`/`Talk`/`Say`/`Sale`/`OpenBox`/`Pay`/`AddEventItem`/`CloseMission`/timer | 14 script + header + trigger | registered | đã đăng ký | vận hành trận | giữ nguyên (**cập nhật M-chest1:** `OpenBox` không còn stub message; nó đặt `ScriptOutcome::open_box`/`Role::active_box` và gửi dòng `box`/`boxitem`/`box_end`, xem mục M-chest1 cuối file) |
| `GetPMParam`/`SetPMParam` | **không có trong 14 script repo và header repo** (grep 0 hit; server1 chỉ có ở `主角死亡.lua:31-32`, `主角死亡1.lua:35-36`) | `:1503`, `:1706` engine_missing | chưa có | backlog (script chết người chơi `主角死亡*.lua` chưa port vì header repo không có `SetDeathScript`) | chưa cài ở M-songjin2; **Cập nhật M-songjin3:** đã cài `GetPMParam/SetPMParam` (bảng test `mission_player_params_match_km_mission_bounds_and_clear_with_mission`); **M-songjin4:** 2 script `主角死亡*.lua` đã port và dùng trong trận thật (xem cuối file) |
| `SubWorldID2Idx` | **không có trong 14 script/header**; chỉ server1 `定时任务触发.lua:4` (scheduler) + script server1 khác | `:36` engine_missing | chưa có | backlog scheduler | chưa cài; cần bảng slot `WorldSet` (index slot 0..60, không phải MapList id) |
| `SetGlbValue`/`GetGlbValue` | **không có trong 14 script/header**; chỉ server1 `定时任务触发.lua:3` + mission/battles server1 khác | `:156`, `:140` engine_missing | chưa có | backlog scheduler/khác | chưa cài; bản C++ gốc trong repo không có binding Lua (chỉ có `g_TaskGlobalValue` nội bộ `KPlayerTask.cpp:14`), không tự chế |
| `RevivalAllNpc` | `宋金战场pk大战.lua:8` (trigger cũ) | engine_missing (csv cũ) | đã đăng ký (`cb_revival_all_npc`) | vận hành trận | giữ nguyên |
| `GetRepute`/`GetLeadLevel`/`CheckGoFight`/`ShowTheKing`/`GiveBackBonus`/`HideNpc`/`SetTempRevPos`/`SetPunish`/`SetCreateTeam`/`SetDeathScript`/`SetPKFlag`/`ForbidChangePK`/`LeaveTeam` | không có trong 14 script/header repo (header repo đã cắt các hàm server1 này) | engine_missing/script_defined | chưa có | backlog (header/script khác) | không cài ở lát M-songjin2 này; không sửa script/header. **Cập nhật T2-sects:** `GetRepute` đã được đăng ký (đọc cột `repute` của caller); **Cập nhật M-songjin4:** `SetDeathScript` + `NpcIdx2PIdx` + hook chết đã cài, header repo khôi phục 4 dòng `SetDeathScript`; `GetLeadLevel`/`CheckGoFight`/`ShowTheKing`/`GiveBackBonus`/`HideNpc`/`SetTempRevPos`/`SetPunish`/`SetCreateTeam`/`SetPKFlag`/`ForbidChangePK`/`LeaveTeam` vẫn backlog |

**Đính chính so với mục M-songjin cũ:** câu “Khi lính chết … `GetPMParam/SetPMParam` chưa có (lỗi ở đoạn cuối)” không đúng với 14 script repo: `宋兵死亡.lua`/`金兵死亡.lua` chỉ dùng `GetMissionV`/`SetMissionV` (khóa 8/9), `GetTask`/`SetTask` (233) và `Msg2Player`; `GetPMParam`/`SetPMParam` chỉ xuất hiện ở 2 script chết người chơi server1 chưa port. Đã sửa câu trạng thái hiện tại ở mục M-songjin bên trên.

### Ngữ nghĩa C++ gốc của các hàm trong phạm vi (trích file:dòng)

| Hàm | C++ gốc / script gốc | Ngữ nghĩa đã chốt | Rust |
|---|---|---|---|
| `Msg2MSGroup` | đăng ký `original-jxonline-minhphung/shared/Core/Src/ScriptFuns.cpp:5160`; `LuaMissionMsg2Group` `:4198-4220`; `KMission::Msg2Group` `original-jxonline-minhphung/shared/Core/Src/KMission.h:148-167` | `(missionid, strMsg, group)`: mission của subworld hiện tại; bỏ qua nếu `mission<0`/không có chuỗi/`group<0`/chuỗi rỗng; gửi `SendSystemInfo` cho từng bản ghi sống cùng `m_ucPlayerGroup == ucGroup`; trả 0. | `cb_msg2ms_group` trong `lua_vm.rs`: kiểm đúng điều kiện, chụp danh sách `player_index` nhóm ngay lúc gọi (`mission_group_messages` + `mission_group_targets`), listen phát sau lượt chạy nên tin trước `CloseMission` vẫn tới người nhận đã chụp. |
| `AddGlobalCountNews` | đăng ký `ScriptFuns.cpp:4981`; `LuaAddGlobalCountNews` `:513-560` | cần ≥2 tham số; tham số 1 chuỗi/id tin, tham số 2 thời lượng `nTime` (≤0 thành 1) cho gói `UI_NEWSINFO`; server gọi `BroadcastGlobal` tới toàn server; trả 0. | `cb_add_global_count_news`: cần ≥2 tham số, chuyển chuỗi qua overlay, **bỏ tham số `nTime`** (không lưu thời lượng), đẩy `ScriptOutcome::global_news`; chưa có kênh `UI_NEWSINFO` — `listen.rs::deliver_global_news` gửi `msg` thường vào `pending_msgs` mọi role online. |
| `AddLeadExp` | đăng ký `ScriptFuns.cpp:5031`; `LuaAddLeadExp` `:4627-4639`; `KPlayer::AddLeadExp` `original-jxonline-minhphung/shared/Core/Src/KPlayer.cpp:2483-2511` (guard chết/revive `Npc[m_nIndex].m_Doing == do_death || do_revive` ở `:2487-2488`); bảng `KPlayerSet.cpp:716-793`, dữ liệu `data/server/settings/npc/player/level_lead_exp.txt` (100 dòng, cột `经验`) | cần ≥1 tham số; cộng `lead_exp`; nếu đạt ngưỡng cấp hiện tại (`GetLevelExp(level)`) thì nâng cấp qua bảng; trần `MAX_LEAD_LEVEL=100`; **không làm gì nếu nhân vật đang chết/revive**. | `cb_add_lead_exp` + `CharacterStats::add_lead_exp`; bảng nạp vào `PlayerTables.lead_level_exp`; lưu DB cột `lead_exp`,`lead_level` (schema v6). **M-songjin2-fix:** `add_lead_exp` return khi `life <= 0` (Rust revive đồng bộ trong `combat::revive_role`, không có cờ `do_death/do_revive` bền; `life <= 0` là trạng thái chết engine dùng ở guard thuốc/test), áp cho cả self lẫn đích qua `TargetOp::LeadExp` (`apply_target_writes`). |
| `AddRepute` | đăng ký `ScriptFuns.cpp:4989`; `LuaModifyRepute` `:154-178`; `GetRepute` `:181-190`; `TASKVALUE_REPUTE = 100` (`KTaskFuns.h:15`) | cộng/trừ danh vọng trong task value 100 (`m_cTask.SetSaveVal(100, ...)`); `GetRepute` đọc task 100; không phát hiệu ứng khác. | `cb_add_repute` + `CharacterStats.repute`, lưu DB cột `repute` riêng (schema v6) chứ không dùng task value 100; `GetRepute` chưa đăng ký ở lát này — **đã đăng ký ở T2-sects** (đọc `ctx.player.stats.repute` của caller, cùng nguồn với `AddRepute`; repo hiện không có script `GetTask/SetTask(100)` nên không lệch runtime). |
| `WinBonus` | **không phải C++**: `functions.csv:768` `script_defined`; định nghĩa gốc `server clone/server1/script/missions/宋金战场pk战/宋金战场头文件.lua:123-220` | `(WinGroup, LoserGroup)`: `LCount=GetMissionV(Loser+4)`, `WCount=GetMissionV(Win+4)`, `TotalMoney=(LCount+WCount)*MS_SIGN_MONEY*0.9`, `Bonus=TotalMoney/số người thắng` (fallback 3000); mỗi người thắng: `Earn(Bonus+3000)`, `AddLeadExp(500)`, `AddRepute(3)`, `Msg2Player`, `AddItem` random 1 trong 14 món `sj_aryItems` (`AddItem(arySelItemID[1..6], 0)`); ghi nhận người `SJKILLNPC`/`SJKILLPK` cao nhất; người giết NPC cao nhất được `AddItem(0,2,p1,p2,p3,p4,6,6,0,0,0,0)` (giới tính nam `p1 0..6`, nữ `7..13`; `p2 8..9`, `p3 0..4`, `p4 50..70`) + `AddRepute(30)` + thông báo; người PK cao nhất `AddRepute(15)`+`AddLeadExp(5000)`; trả `resultstr`. | `cb_win_bonus`: port đúng công thức/thứ tự/server1; áp trực tiếp lên caller view, áp lên role khác qua `TargetOp::EarnCash/LeadExp/Repute/AddItem/Message` (dùng snapshot `TargetView.tasks/sex` cho `GetTask`/`GetSex` của đích); nhánh random `sj_aryItems` (genre 6) **chỉ gửi message, không gọi `AddItem`** (catalog Rust chưa có genre 6); nhánh áo người giết NPC nhiều nhất gọi `win_bonus_add_item(ctx, 0,2,p1,p2,p3,p4,[6,6,0,0,0,0])` nên thêm áo nếu catalog khớp, truyền đủ luck `p4` + itemLevel `6,6` (đã đóng limitation cũ bỏ `p4`/`6,6` ở M-additem-args; áo nhận 2 dòng magic prefix+postfix); `Msg2Player` trong WinBonus gửi đúng từng đích. |
| `RevivePos` `[44]` | `KSubWorldSet::GetRevivalPosFromId` `original-jxonline-minhphung/shared/Core/Src/KSubWorldSet.cpp:141-166`; `LuaSetPlayerRevivalPos` `ScriptFuns.cpp:2120-2151`; `SetLogoutRV` `:4494` | `SetRevPos(world, idx)` lưu `(world, idx)`; lúc chết `GetRevivalPosFromId` đọc `[world]` + `idx=x,y` của `RevivePos.ini`; Client_VLTK/server1 đều có `[44]\r\nregion=49,50\r\n49=28352,143968\r\n50=50720,102880`. | Port nguyên 5 dòng (CRLF, đúng byte) vào `data/server/settings/RevivePos.ini` sau `[101]` trước `[103]` (dòng 107-111); giữ các section cũ. |

### Dữ liệu và engine đã sửa

- `data/server/settings/RevivePos.ini`: thêm `[44]` đúng byte server1 (`49=28352,143968`, `50=50720,102880`); `SJ_JoinS`/`SJ_JoinJ` của header repo vốn đã gọi `SetRevPos(44,49)`/`SetRevPos(44,50)`; `GameOver` gọi `SetRevPos(78,33)/(100,45)` và `NewWorld(44,…)` như cũ. Cả chết (`combat::revive_role`) lẫn 土地符 (`use` → `resolve_revive_target`) dùng chung `resolve_revive_target` nên giờ về đúng điểm trại hai phe. Không sửa script/header Tống Kim; không đụng client.
- `lua_vm.rs`: thêm `Msg2MSGroup`, `AddGlobalCountNews`, `AddLeadExp`, `AddRepute`, callback `WinBonus` fallback (đúng ngữ nghĩa `server1` header); `ScriptOutcome` thêm `mission_message_targets`, `mission_group_messages`, `mission_group_targets`, `global_news`; `MissionState::recipients_group`; `TargetView` thêm `sex`/`tasks` (snapshot cho `WinBonus`); `TargetOp` thêm `EarnCash`, `LeadExp`, `Repute`, `AddItem`; `cb_msg2ms_all` chụp recipient snapshot ngay lúc gọi để tin gửi trước `CloseMission` vẫn phát được.
- `player.rs`: `CharacterStats` thêm `lead_exp` (mặc định 0), `lead_level` (1), `repute` (0); `add_lead_exp` + `PlayerTables::lead_level_for_exp` đọc `level_lead_exp.txt`; `store.rs`: schema v6 thêm cột `lead_exp`, `lead_level`, `repute`, migrate v1..v5 → v6; snapshot/load/persist trong `listen.rs`.
- `listen.rs`: áp các `TargetOp` mới cho role đích (và ghi `inv_lines`/persist), phát `mission_group_messages`/`global_news` cùng `mission_messages` ở cả 3 đường (script role, timer role, timer mission); tin nhóm chỉ tới đúng group; tin toàn server tới mọi role online.

### Test chứng minh (mới)

- (a) `lua_vm::tests::add_lead_exp_add_repute_and_global_count_news_apply_to_caller_and_target`: `AddLeadExp(500)` → `lead_exp=500`, `lead_level=2` theo bảng thật; `AddRepute(3)` → 3; `PlayerIndex=2` tạo `TargetOp::LeadExp(5000)`,`Repute(15)`; `AddGlobalCountNews('server news',3)` → `out.global_news`; 1 tham số no-op.
- (a) `lua_vm::tests::msg2ms_group_targets_only_that_group_and_captures_recipients_before_close`: mission 53/1 có group1+group2; `Msg2MSGroup(1,'to-jin',2)` chỉ chụp `player_index 2`; group âm/chuỗi rỗng/mission không tồn tại no-op.
- (b) `lua_vm::tests::real_songjin_soldier_death_scripts_count_mission_npc_deaths_and_show_king`: chạy thật `宋兵死亡.lua`/`金兵死亡.lua` (header repo) → tăng mission V8/V9, task 233, `CheckShowKing` đặt V11/V12=1 đúng ngưỡng 100 lính + 50 người; State≠2 không đếm.
- (b) `lua_vm::tests::real_songjin_general_death_winbonus_closes_mission_and_rewards_only_winners`: chạy thật `宋方大将死亡.lua` + `金方大将死亡.lua` (header repo, mission script thật) → mission 44/1 đóng; với một winner mỗi phe: cash `(1+1)*3000*0.9+3000 = 8400`, `lead_exp=500`, `lead_level=2`, `repute=33` (3+30), 1 áo cấp 8/9; `Msg2MSAll/Msg2MSGroup` đúng group; `global_news` chứa tên winner; loser không nhận reward write.
- (b) `listen::tests::songjin_general_death_rewards_both_winning_players_over_real_scripts`: 2 winner cùng phe Kim + 1 loser phe Tống (script thật, world 44 thật, item catalog thật) → mỗi winner nhận 5700 lượng (2700 bonus + 3000), `lead_exp=500`; người giết NPC nhiều nhất (`JinTwo`) nhận thêm +30 repute + 1 áo; loser 0 cash/lead/repute/bag; DB lưu `(5700,500,2,33)` + 1 item; `Msg2MSGroup` chỉ tới winner, `Msg2MSAll` tới cả loser, `AddGlobalCountNews` tới cả 3 sau khi mission đóng.
- (c) `combat::tests::real_revive_pos_ini_matches_known_points`: có `(44,49)=(28352,143968)`, `(44,50)=(50720,102880)`. `listen::tests::songjin_world44_death_and_town_portal_use_ported_revive_points`: role chết trong world 44 với `rev_pos=(44,49)` (NPC đánh thật qua `tick_npcs`, map 44 thật) → `pending_warp=(44,28352,143968)`, nhận `msg Bạn bị trọng thương...` + `warp 44 28352 143968`; role dùng 土地符 với `rev_pos=(44,50)` → `warp 44 50720 102880`, `ok use`, mất符, `return_pos` ghi lại điểm cũ, `fight_state=0`.
- (d) Hồi quy: toàn bộ test cũ xanh nguyên văn (boot/region/signup/close/OpenMission dup, M-mgr/M-mgr2/M-mgr3, city talker, obj, shop, potion/tick…). Schema migration v1→v6 / v3→v6 / v4→v6 đã có test fixture từ trước và cập nhật kỳ vọng version 6; **nhánh v5→v6 có trong `init_schema` nhưng trước M-songjin2-fix chưa có test fixture v5 riêng** — đã bổ sung fixture `PRAGMA user_version=5` ở M-songjin2-fix (xem mục dưới). Không đổi dữ liệu hành vi khác. `cargo test -q --workspace`: trước M-songjin2-fix client 97, gameserver 257 + 16 integration, crates còn lại 7+2+1+14+10; sau M-songjin2-fix gameserver 262 + 16 integration (client/crates khác giữ nguyên) đều 0 failed.
- Fail-before: khi chưa có các callback (trước commit), script đại tướng gọi `WinBonus`/`Msg2MSGroup`/`AddGlobalCountNews` nil-call → Lua error, mission 44/1 không đóng, winner không nhận tiền/lead/repute/item; `RevivePos.ini` không có `[44]` → `resolve_revive_target` trả None, rơi fallback spawn center thay vì tọa độ trại `(44,28352,143968)/(44,50720,102880)`.

### Giới hạn còn lại (backlog tường minh)

- **Lịch tự mở mission theo giờ (đã đóng ở M-songjin3)**: `定时任务触发.lua` (server1) trước đây cần scheduler + `SubWorldID2Idx`/`SetGlbValue`/`GetGlbValue`; 3 API này không có trong 14 script/header repo nên không cài ở lát M-songjin2. M-songjin3 đã cài scheduler `system_time_task` (đọc `settings/systemtimetask.txt`, chạy `main()` theo giờ server, clock giả lập trong test) + `SubWorldID2Idx`/`GetGlbValue`/`SetGlbValue`/`RunMission` + port `定时任务触发.lua`/`宋金战场消息触发器.lua`; trận tự mở 20:00 hằng ngày và tự đóng qua timer 4/5 → `CloseMission`/`GameOver` (xem mục M-songjin3 cuối file).
- **Script chết người chơi `主角死亡.lua`/`主角死亡1.lua`** của server1 chưa port (header repo không có `SetDeathScript`): `SetDeathScript`/`SetTempRevPos`/`SetPunish`/`SetPKFlag`/`ForbidChangePK`/`LeaveTeam` vẫn backlog. **Cập nhật M-songjin3:** API `SetPMParam`/`GetPMParam` (param1/param2 theo từng slot `dataIndex` trong `KMission.h:30-92`, `ScriptFuns.cpp:4400-4462`) **đã được cài** kèm test biên (mặc định 0, xóa khi CloseMission/EndMission, reset khi AddPlayer); hai script `主角死亡*.lua` vẫn backlog vì chưa có `SetDeathScript`/`NpcIdx2PIdx`/hook chết theo `PlayerIndex`. Không ảnh hưởng đường lính chết/đại tướng chết đã chạy ở trên. **Cập nhật M-songjin4:** hai script `主角死亡.lua`/`主角死亡1.lua` **đã được port**; `SetDeathScript`/`NpcIdx2PIdx`/hook chết trước revive + `GetTask/SetTask` theo `PlayerIndex` **đã được cài**, header repo khôi phục 4 dòng `SetDeathScript`; `SetTempRevPos`/`SetPunish`/`SetPKFlag`/`ForbidChangePK`/`LeaveTeam`/`SetCreateTeam` vẫn backlog (không được 2 script chết gọi). Xem mục M-songjin4 cuối file.
- `GetRepute`/`GetLeadLevel`: `GetRepute` **đã đăng ký ở T2-sects** (đọc cột `repute` của caller, cùng nguồn với `AddRepute`; C++ đọc task value 100 nhưng repo không có script `GetTask/SetTask(100)`); `GetLeadLevel` còn backlog (chỉ lưu state `lead_exp`/`lead_level`); `AddRepute`/`AddLeadExp` giờ đã đăng ký nên các script có guard `if AddRepute then` (trước đây bị bỏ qua) sẽ thực thi nhánh đó; toàn bộ test hiện có vẫn xanh (đã kiểm).
- `WinBonus` hiện là callback engine fallback vì header repo đã bị cắt hàm (ràng buộc lát này không sửa script/header Tống Kim). Khi port lại đầy đủ header server1 (cho `ShowTheKing`/`GiveBackBonus`/`CheckGoFight`/`SetTempRevPos`/`SetPunish`/`SetDeathScript`/`SetPKFlag`/`ForbidChangePK`/`LeaveTeam`), nên đưa `WinBonus` về đúng header Lua và giữ callback làm fallback; lúc đó cần mở rộng `Msg2Player`/`Earn`/`AddItem`/`GetTask`/`GetSex` đích `PlayerIndex` cho Lua gọi trực tiếp.
- Món random `sj_aryItems` truyền `AddItem(6, …)` (genre 6) — catalog Rust hiện chỉ có genre 0/1/4/5/10 (theo dữ liệu `settings/item`), nên `cb_win_bonus` hiện **chỉ gửi message tên món trúng, không gọi `AddItem`**; `cb_add_item` vẫn trả 0 nếu script khác gọi genre ngoài 0/1, chưa tự thêm bảng item ngoài dữ liệu repo. Người giết NPC nhiều nhất vẫn nhận áo `AddItem(0,2,…)` thật; **cập nhật M-additem-args:** `make_item_for_args`/`win_bonus_add_item` nay nhận đủ 12 tham số C++ (`p4` luck + `[6,6,0,0,0,0]` itemLevel) và sinh 2 dòng magic như C++ (limitation bỏ luck/itemLevel cũ đã đóng).
- Client đồ hoạ chưa chạy kiểm world 44/战役 trong lát này (như M-songjin).

## M-songjin2-fix — vá các finding verifier của M-songjin2

- **Guard chết cho `AddLeadExp`** (`bins/gameserver/src/player.rs` `CharacterStats::add_lead_exp`): thêm `if self.life <= 0 { return; }` sau trần cấp 100. Căn cứ C++ `KPlayer::AddLeadExp` `original-jxonline-minhphung/shared/Core/Src/KPlayer.cpp:2483-2496` (bản `server/LINUX/Core/KPlayer.cpp:2487-2488` bỏ qua khi `m_Doing == do_death || do_revive`). Đối chiếu engine Rust: không có trường/cờ `do_death/do_revive` bền vì `combat::hit_role`/`tick_role_poison` gọi `revive_role` đồng bộ ngay khi `life <= 0` (hồi đầy `life`, đặt `pending_warp`); trạng thái chết mà engine/test dùng là `life <= 0` (cùng guard `CharacterStats::tick_potion_over_time`). Vì guard nằm trong `add_lead_exp`, nó áp cho cả gọi self (`cb_add_lead_exp`, `win_bonus_lead_exp` self) lẫn đích khác qua `TargetOp::LeadExp` (`listen.rs::apply_target_writes` gọi `role.stats.add_lead_exp` trên role đã nạp của đích). Test: `player::tests::add_lead_exp_skips_dead_character_and_rewards_living`; `listen::tests::songjin_general_death_skips_lead_exp_for_dead_winner_and_rewards_living_one` (caller winner chết `life=0`: cash 5700/repute 3 nhưng `lead_exp=0`; winner sống cùng phe nhận `lead_exp=500`, `lead_level=2`, +30 repute + áo qua `TargetOp`).
- **Thứ tự `GetNextPlayer` và tie top killer trong `WinBonus`**: không đổi `MissionState::next_player`; `.iter().rev()` (add order mới nhất trước) **đúng** C++. Căn cứ: `KMission::AddPlayer` `server/LINUX/Core/KMission.h:329-344` gọi `m_UseIdx.Insert(i)`; `KLinkArray::Insert` `server/LINUX/Engine/KLinkArray.cpp:44-58` chèn vào **đầu** danh sách liên kết (`pNode[nIdx].nNext = pNode[0].nNext; pNode[0].nNext = nIdx`), nên `m_UseIdx.GetNext(0)` duyệt **mới thêm trước**, không phải theo slot-index tăng; `KMission::GetNextPlayer` `KMission.h:193-214` chỉ gọi `GetNext`. Rust `Mission::players` append khi thêm và `next_player` duyệt `.rev()` nên cùng thứ tự add order mới nhất trước (kể cả khi slot-index tăng/giảm khác thứ tự add). Do đó các kỳ vọng M-mgr/M-mgr2/M-mgr3 hiện có (“newest-first”) giữ nguyên, không đổi test cũ; `WinBonus` strict `>` chọn người đầu tiên gặp trong vòng lặp = người được add sau cùng, đúng C++. Test tie mới `listen::tests::songjin_winbonus_tie_picks_newest_added_top_killer_like_cpp_get_next_player`: 2 winner cùng 5 điểm top killer, wj1 (PlayerIndex 1) add trước, wj2 (PlayerIndex 2) add sau → `next_player` trả wj2 trước; wj2 nhận +30 repute + áo, wj1 chỉ +3 repute, không áo.
- **`AddItem` áo trong `WinBonus`** (lịch sử finding M-songjin2): C++ header server1 `宋金战场头文件.lua:188,196` gọi `AddItem(0,2,p1,p2,p3,p4,6,6,0,0,0,0)` (`LuaAddItem` `ScriptFuns.cpp:1509-1557`: argc≥7; arg6=`nLuck`, arg7..12=`nItemLevel[0..5]`). Trước M-additem-args Rust `cb_add_item` chỉ đọc arg 1..5 và `make_item_for_args` chỉ có 5 tham số, catalog không mô hình hóa luck/itemLevel/magic cho đường này → khi đó thêm áo template `(0,2,p1,p2,p3)` (quality 0, không magic) và limitation bỏ `p4` luck + `6,6` itemLevel. **Trạng thái mới (M-additem-args):** đã cài đủ 12 arg + sinh magic theo `Gen_MagicAttrib`; `win_bonus_add_item` truyền `p4` + `[6,6,0,0,0,0]`; test mới `real_songjin_winbonus_armor_receives_two_magic_lines_from_p4_and_6_6_args` khẳng định áo winner có đúng 2 dòng magic (prefix+postfix, series khớp, req_level≤6), quality 1. Các test M-songjin2 cũ vẫn xanh nguyên văn (chỉ kiểm detail/level/túi).
- **`AddGlobalCountNews` / `sj_aryItems` / `repute`**: `cb_add_global_count_news` chỉ kiểm ≥2 tham số rồi **bỏ tham số thứ 2 `nTime`**, và engine chưa có kênh `UI_NEWSINFO` như C++ `LuaAddGlobalCountNews` (`ScriptFuns.cpp:513-560` tạo gói `UI_NEWSINFO` kèm `nTime` rồi `BroadcastGlobal`) — Rust phát chữ qua `ScriptOutcome::global_news` → `deliver_global_news` đẩy `msg` thường vào `pending_msgs` mọi role online. Nhánh random `sj_aryItems` trong `WinBonus` hiện **chỉ gửi message**, không gọi `AddItem` vì catalog chưa có genre 6. `AddRepute` lưu cột DB riêng `repute` (schema v6) thay vì task value 100 như C++ (`TASKVALUE_REPUTE` `KTaskFuns.h:15`, `LuaModifyRepute` `ScriptFuns.cpp:154-178`); `GetRepute` đã đăng ký ở T2-sects (cùng cột `repute` với `AddRepute`, không đọc task 100), `GetLeadLevel` còn backlog.
- **Test DB thật (`store.rs` + `listen.rs`)**: `store::tests::sqlite_migration_v5_to_v6_adds_lead_and_repute_columns_with_defaults` dựng fixture `PRAGMA user_version=5` (bảng `characters` có dữ liệu sample đầy đủ v5, không có 3 cột `lead_exp`/`lead_level`/`repute`, probe 0 cột trước migrate) → mở `SqliteStore` thành version 6, dữ liệu cũ nguyên vẹn, 3 cột nhận default `0/1/0`; `store::tests::sqlite_file_reopen_persists_non_default_lead_exp_level_repute_and_item` dùng file SQLite tạm, save `lead_exp=4321, lead_level=7, repute=88` + item có magic, load, đóng, mở lại đọc đúng cả 3 giá trị + item. `listen::tests::songjin_general_death_rewards_both_winning_players_over_real_scripts` chuyển từ `InMemoryStore` sang `SqliteStore` file tạm: persist hai winner (khác path/task), logout, thay bằng kết nối `SqliteStore::open` mới trên cùng file, relog thật 2 winner + loser và khẳng định lại cash/lead_exp/lead_level/repute/bag + loser không thưởng.
- **Hồi sinh world 44 đủ 2×2**: `listen::tests::songjin_world44_death_and_town_portal_use_ported_revive_points` giữ 2 ca cũ (chết `(44,49)` + 土地符 `(44,50)`) và bổ sung 2 ca thiếu: chết `(44,50)` (Kim) + 土地符 `(44,49)` (Tống); 2 ca mới dựng `rev_pos` qua chính header thật (`SJ_JoinJ`/`SJ_JoinS` gọi `SetRevPos`) thay vì gán chay, khẳng định warp `(44,50720,102880)` / `(44,28352,143968)`, `return_pos`, `fight_state=0`, mất 土地符.
- **Kiểm chứng**: `cargo test -q --workspace` → client 97 passed; gameserver 262 + 16 integration passed; các crate còn lại 7+2+1+14+10 passed; 0 failed; gate `~/harness/gates/verify.sh .` PASS.
- **Tài liệu**: sửa câu cũ `BAO_CAO.md:3347` (không còn mô tả `RevivePos.ini` thiếu `[44]` như trạng thái hiện tại), sửa `BAO_CAO.md:3412` (v5→v6 trước đây có nhánh migrate nhưng thiếu fixture v5, nay đã bổ sung), ghi rõ các limitation ở trên; không sửa script/header/dữ liệu Tống Kim, không nạp map, không chạm client/M-mgr3/OpenMission/pending_warp.

Commit local-only, chưa push.

## M-additem-args — `AddItem` đủ 12 tham số C++ (arg6 luck, arg7..12 itemLevel) + sinh magic theo `Gen_MagicAttrib`, nối `WinBonus`

### Đối chiếu C++ gốc (trích file:dòng)

- Đăng ký & chữ ký: `original-jxonline-minhphung/server/LINUX/Engine/ScriptFuns.cpp:1508` (`/*AddItem(nItemClass, nDetailType, nParticualrType, nLevel, nSeries, nLuck, nItemLevel..6)*/`), `:5016`; thân `LuaAddItem` `:1509-1557`.
- `LuaAddItem` `:1519-1525`: `nParamNum = Lua_GetTopIndex(L)`; **argc < 7 → log + push 0, không tạo item**. `:1527-1532`: arg1=`nItemClass` (genre), arg2=`nDetailType`, arg3=`nParticularType`, arg4=`nLevel`, arg5=`nSeries`, arg6=`nLuck`. `:1533-1550`: `nItemLevel[6]` zero; arg7=`nItemLevel[0]`; nếu argc≥12 đọc tiếp arg8..12 vào `nItemLevel[1..5]`, ngược lại (argc 7..11) copy `nItemLevel[0]` cho cả 6 slot. `:1552`: `ItemSet.Add(nItemClass, nSeries, nLevel, nLuck, nDetailType, nParticularType, nItemLevel, g_SubWorldSet.GetGameVersion())`.
- `KItemSet::Add` `original-jxonline-minhphung/server/LINUX/Core/KItemSet.cpp:163-204`: switch genre; `item_equip=0` → `ItemGen.Gen_Equipment(nDetailType, nParticularType, nSeries, nLevel, pnMagicLevel, nLuck, nVersion, pItem)` (`:179`); `item_medicine=1` → `ItemGen.Gen_Medicine(nDetailType, nLevel, nVersion, pItem)` (`:182`, **không dùng series/particular/luck/itemLevel**). Enum `ITEMGENRE` `KItem.h:44-51` (`item_equip=0, item_medicine=1, item_task=4, item_townportal=5`).
- `Gen_Equipment` `original-jxonline-minhphung/server/LINUX/Core/KItemGenerator.cpp:193-284`: lưu `nGeneratorLevel[0..5]` + `nLuck` (`:208-213`); template index `i = nParticularType * 10 + nLevel - 1` (`:222`, nên arg4=`nLevel` là **grade 1..10 của template**, không phải `req_level`; khớp cột `等级` catalog Rust); base stats `SetAttrib_CBR(pEqu)` (`:272`), `SetSeries(nSeriesReq)` (`:273`), magic `Gen_MagicAttrib(nDetailType, pnaryMALevel, nSeriesReq, nLucky, sMA, nGameVersion)` (`:279`) rồi `SetAttrib_MA(sMA)` (`:281`).
- `Gen_MagicAttrib` `KItemGenerator.cpp:295-460` (chú thích `:288-292`: `pnaryMALevel` là **level yêu cầu của magic attrib cho 6 slot**; `nLucky` là luck):
  - `:311-315`: duyệt slot `i=0..5`; slot level `== 0` → **break** (mọi slot sau bị bỏ, kể cả nếu args sau khác 0).
  - `:320-325`: `GetCMIT(1 - (i & 1), nType, nSeriesReq, pnaryMALevel[i])` → slot chẵn (0,2,4) là **prefix**, slot lẻ (1,3,5) là **postfix** (cột `是否前缀`=1 là prefix, `KBasPropTbl.cpp:199` dùng thẳng `m_nPos`; `InitMAIT` `:172-230` nạp row vào `m_CMAIT[pos][type][series][level-1]` nếu `DropRate[type]!=0`, `m_nClass==-1` thì mọi series 0..4, level từ `m_nLevel` tới 10; `GetCMIT` `:363-384` trả NULL nếu `nLevel` ngoài 1..10 → break).
  - `:344`: `nDecide = GetRandomNumber(0, 100 - 1) / (1 + nLucky * 20 / 100)` (`GetRandomNumber` inclusive `KCore.h:171-174`; integer division). `:346-380`: row loại nếu `m_nUseFlag`, `(DropRate[nType]) <= nDecide` (`:362`), hoặc trùng `nPropKind` (= cột `属性调整类别`/attr_id) với dòng đã chọn (`:365-377`). `:384-388`: không còn candidate → break. `:391-394`: chọn đều 1 candidate. `:399-412`: `nValue[0..2] = GetRandomNumber(min,max)` từ `参数1..3`; Rust `MagicLine` chỉ mang `attr_id:val` (param1) như mọi đường item hiện có (xem limitation). `:432-441`: slot còn lại = 0; `:444-451`: reset `m_nUseFlag`; trả `TRUE` (`:452`).
- `KItem::SetAttrib_MA` `original-jxonline-minhphung/server/LINUX/Core/KItem.cpp:275-290`: chép 6 magic attrib vào `m_aryMagicAttrib[0..5]`.
- `LuaGetPlayerLucky` `ScriptFuns.cpp:2907-2928` (đăng ký `:5079`): `GetLucky([type])`, type 0/1/2 trả `m_nCurLucky`/`m_nLucky`, khác → nil. Dữ liệu `data/server/settings/npc/player/NewPlayerBaseAttribute.ini:6,13,20,27,34`: cả 5 hệ `Lucky=0`; grep script repo chỉ có 1 lời gọi `GetLucky()` (`西南北区/江津村/路人npc/西南北区--江津村-路人3虎子对话.lua:57`), không có script đổi luck.

**Kết luận mapping (xác nhận mapping cũ của Rust đúng cho arg1..5):**

| Arg | C++ | Ngữ nghĩa thật | Rust sau lát này |
|---|---|---|---|
| 1 | `nItemClass` | genre: 0=equipment (`Gen_Equipment`), 1=medicine (`Gen_Medicine`), 4=task, 5=townportal | nhận `0` và `1`; genre khác vẫn trả 0 (repo không có call active genre 4/5/6; `sj_aryItems` genre 6 vẫn backlog) |
| 2 | `nDetailType` | loại (detail 0..9), chọn file bảng equipment / dòng potion | `detail` 0..9 khớp `具体类别` |
| 3 | `nParticularType` | particular (biến thể trong detail) | `particular` 0..255 khớp `详细类别` |
| 4 | `nLevel` | grade 1..10 của template (`nParticularType*10 + nLevel - 1`), không phải level yêu cầu | `level` khớp cột `等级` (giữ nguyên) |
| 5 | `nSeries` | hệ 0..4 (Kim/Mộc/Thủy/Hỏa/Thổ) | `series` 0..4 (thiếu arg5 → 0 như cũ) |
| 6 | `nLuck` | chỉ dùng trong `Gen_MagicAttrib`: chia `nDecide` (`1 + luck*20/100`) → luck càng cao càng dễ qua ngưỡng drop rate | đọc `arg(6)`, thiếu → 0; truyền vào `make_add_item`/`gen_script_magic` |
| 7..12 | `nItemLevel[0..5]` | level yêu cầu magic attrib cho 6 slot xen kẽ prefix/postfix; `0` dừng ngay; argc≥12 đọc riêng arg8..12, argc 7..11 copy arg7 cho cả 6 slot | đọc đủ arg7..12 đúng luật copy; truyền `[i32;6]` vào `gen_script_magic` |

**Lệch argc có chủ ý (giữ tương thích ngược):** C++ đòi argc≥7; Rust vẫn nhận argc≥4 như M2.3 vì dữ liệu repo thật có **3 call 5 args** (`中原南区/稻香村/npc/稻香村_小龙对话.lua:27`, `.../稻香村_小兰对话.lua:31,34`), **19 call 6 args** (阿芳 2, 小渔 2, 虎子 1, 虎子爹 2, 吴红梅 2, 落魄子弟 10) và test cũ `add_item_dispatches_by_first_argument_type`, `baling_newbie_task_46/48` gọi 5–6 args; nếu ép ≥7 sẽ phá các script/task này. Với argc<7: `series` thiếu=0, `luck` thiếu=0, `item_levels=[0;6]` → `gen_script_magic` dừng ngay slot 0 → **giữ đúng item template/quality 0/không magic như trước** cho mọi call cũ 4–6 args.

### Phần đã cài thật

- `bins/gameserver/src/item.rs`:
  - `ItemCatalog::find_template_in_genre(genre, detail, particular, level)` (`:656-669`); `find_template` cũ giờ gọi genre 0 (`:652-654`) nên không lẫn potion detail 0..4 với equipment.
  - `ItemCatalog::make_add_item(tpl_idx, uid, series, luck, item_levels, seed)` (`:695-724`): dựng item từ `make_shop_item` (giữ tương thích shop/drop), genre 0 mới chạy `gen_script_magic`; magic rỗng → quality 0; có magic → quality 1 và (nếu dòng hiện attr_id 42 như `roll_equip_drop`) giảm `req_level` theo `(100 - val)`; price/req_sex/base stats giữ template như C++ `SetAttrib_CBR`. Genre 1 chỉ trả template potion, bỏ qua luck/itemLevel đúng `Gen_Medicine`.
  - `gen_script_magic` (`:726-775`): triển khai đúng lần lượt `Gen_MagicAttrib`: slot parity prefix/postfix, `divisor = max(1, 1 + luck*20/100)`, `nDecide = rand(0..99)/divisor`, lọc `is_prefix`, `req_level <= ma_level`, `series_req` none/khớp, `drop_rates[detail] > 0`, `> nDecide`, `attr_id` chưa dùng, chọn đều candidate, val đều `[min_val, max_val]`, level 0/ngoài 1..10 dừng. RNG `splitmix(seed)` tách riêng khỏi `roll_equip_drop` (drop/pool/shop không đổi).
- `bins/gameserver/src/lua_vm.rs`:
  - `read_add_item_args` (`:1864-1899`): đọc đủ 12 arg C++ (genre/detail/particular/level/series/luck/item_levels); `cb_add_item` (`:1901-1946`) dùng chung, lookup genre-aware, đẩy item vào túi + message + `bag_changed` như cũ.
  - `cb_get_lucky` (`:1354-1364`, đăng ký `GetLucky` `:2885`): type 0/1/2 trả 0 (theo `NewPlayerBaseAttribute.ini`), khác nil; mở đường chạy thật script 虎子.
  - `make_item_for_args` (`:2695-2725`) nhận `luck`+`item_levels`; `win_bonus_add_item` (`:2727-2758`) nhận/đẩy đủ; `cb_win_bonus` (`:2839`) gọi `win_bonus_add_item(ctx, max_npc_idx, 0,2,p1,p2,p3,p4, [6,6,0,0,0,0])` thay vì bỏ `p4`/`6,6`. Không sửa script/header Tống Kim, không đổi schema DB, không thêm field `ItemInstance`.
- Dữ liệu magic: `data/server/settings/item/magicattrib.txt` 298 dòng dữ liệu; `ItemCatalog::load` (`item.rs:466-501`) đã nạp `is_prefix` (`是否前缀`), `series_req` (`五行属性要求`, rỗng/`-1`→None), `req_level` (`等级要求`), `attr_id` (`属性调整类别`), `min_val/max_val` (`参数1`), `drop_rates[0..10]` (10 cột chi tiết + bỏ cột 马 vì Rust `detail 0..9`; 43 row chỉ có cột 马/0 drop bị bỏ khỏi `magic_rows` → 255 row, đủ cho detail 0..9). Không tự thêm bảng ngoài dữ liệu repo.

### Kết quả quan sát được / limitation thực chất còn lại

- **WinBonus (`AddItem(0,2,p1,p2,p3,p4,6,6,0,0,0,0)`)**: item áo detail 2 (nam particular 0..6 / nữ 7..13), level 8..9, series 0..4 như cũ; nay **có đúng 2 dòng magic** (slot0 prefix req_level≤6, slot1 postfix req_level≤6, attr_id khác nhau, series khớp, value trong range `magicattrib.txt`), quality 1. Đã kiểm `magicattrib.txt` cho cả 5 series detail 2 level≤6: prefix có ≥8 attr_id khác nhau, postfix có ≥2 → luôn chọn đủ 2 dòng.
- **Luck (`p4` 50..70) với áo WinBonus**: đã truyền và tính `nDecide` đúng C++, nhưng với dữ liệu repo hiện tại **không làm đổi kết quả quan sát được của áo detail 2 ở magic level 6**: mọi row eligible của detail 2 có `req_level<=6` đều có `DropRate 盔甲 >= 100` (row thấp nhất trong detail 2 là `重生` rate 50 nhưng `req_level=10`, không vào slot level 6), trong khi `nDecide = rand(0..99)/divisor <= 99` nên `DropRate > nDecide` luôn đúng với mọi luck 50..70 (và cả luck 0). Vì vậy test WinBonus không assert item khác nhau theo `p4`; đây là tương đương ngữ nghĩa trên dữ liệu này, không phải bỏ arg.
- **Luck có tác dụng thật ở detail khác**: `magicattrib.txt` có row rate thấp 20/50/60/70/80 (vd detail 0/1: 蝙蝠 rate80 req2, 鬼魂 rate70 req5; detail 3/4/9: 清醒 rate20 req4; 重生 rate50 req10). `item::tests::make_add_item_reads_item_levels_and_luck_like_cpp` dùng seed xác định (cùng seed, luck 0 vs 50, detail 0, itemLevel slot0=6) chứng minh output magic khác nhau (candidate bị lọc `DropRate <= nDecide` khi luck thấp, luôn qua khi luck cao chia `nDecide`), và test magic level khác nhau `[6,6,0,0,0,0]` (2 dòng) vs `[6,6,6,6,0,0]` (4 dòng) vs `[0,6,6,6,6,6]` (0 dòng) vs argc 7 `[6;6]` (6 dòng).
- **Limitation thực chất còn lại**: (1) `ItemInstance`/protocol chỉ lưu 1 giá trị magic (`attr_id:val` = `nValue[0]`/`参数1`); C++ sinh thêm `nValue[1]`,`nValue[2]` (`参数2/3`) và một số attr dùng chúng — giới hạn pre-existing của mọi đường item Rust, không mở rộng schema/protocol trong lát này; (2) `ItemInstance`/DB không lưu `GeneratorParam` (`nLuck`, `nGeneratorLevel[0..5]`, `uRandomSeed`, `nVersion`) như `KItem` C++ dùng cho repair price/tooltip; item sau khi tạo không giữ luck/itemLevel trong state (chỉ dùng lúc sinh magic) — không đổi schema DB; (3) genre 4/5/6 cho `AddItem` vẫn không cấp item (genre 0/1 vừa hỗ trợ; `sj_aryItems` genre 6 vẫn chỉ message); (4) `GetLucky` trả 0 vì mọi hệ `Lucky=0` và chưa có dữ liệu/API thay đổi luck trong repo; nếu sau này có cơ chế luck động cần thêm field runtime/persist; (5) `Gen_MagicAttrib` nhận `nGameVersion` nhưng trong bản C++ đọc không dùng, Rust bỏ qua tương đương.
- **Rà 7 file / 25 call active `AddItem` 6–7 args** (grep `data/server/script`, không tính dòng comment): `中原南区/稻香村/npc/稻香村_苏大妈对话.lua:14-16,26-28` (6 call 7 args, genre 1); `两湖区/巴陵县/npc/巴陵县_路人9阿芳对话.lua:67,69` (2 call 6 args); `两湖区/巴陵县/npc/巴陵县_路人4小渔对话.lua:73,75` (2 call 6 args); `西南北区/江津村/路人npc/西南北区--江津村-路人3虎子对话.lua:58` (1 call 6 args, dùng `GetLucky`); `.../西南北区--江津村-路人5虎子爹对话.lua:45,47` (2 call 6 args); `.../西南北区--江津村-路人8吴红梅对话.lua:10,12` (2 call 6 args); `西南北区/成都/成都/路人npc/西南北区-成都府-路人23落魄子弟对话.lua:37,42,47,51,56,61,66,71,76,81` (10 call 6 args). Thêm 3 call 5 args (小龙:27, 小兰:31,34) giữ tương thích. Không có call 12 args trong data/server/script; 12 args chỉ có trong header server1 WinBonus (engine callback).
- **Test mới/chứng minh**:
  - `item::tests::make_add_item_reads_item_levels_and_luck_like_cpp` — template, itemLevel 0/2/4/6 slot, genre 1 bỏ qua luck/itemLevel, luck khác biệt với seed cố định.
  - `lua_vm::tests::add_item_reads_all_cpp_args_genres_and_item_levels` — chạy script Lua qua engine thật với 4 args, 5 args, 7 args genre 0 (6 magic), 7 args genre 1 (potion), 12 args `[6,6,0,0,0,0]` (2 magic), `[6,6,6,6,0,0]` (4 magic), `[0,6,6,6,6,6]` (0 magic).
  - `lua_vm::tests::real_scripts_add_item_six_to_seven_args_apply_without_lua_errors` — chạy thật 苏大妈 (2 nhánh, 6 potion), 虎子爹, 吴红梅, 虎子 (qua `GetLucky`), 落魄子弟 (`accept` 24 lần) không lỗi Lua; kết hợp test cũ `baling_newbie_task_46_xiaoyu_grants_real_boots`/`baling_newbie_task_48_afang_grants_real_helm_after_200_cash_purchase` phủ 阿芳/小渔.
  - `lua_vm::tests::real_songjin_winbonus_armor_receives_two_magic_lines_from_p4_and_6_6_args` — chạy thật script đại tướng Tống Kim, áo winner có 2 magic line khớp `magicattrib.txt`, quality 1.
  - Hồi quy: `add_item_dispatches_by_first_argument_type`, `baling_newbie_task_46/48`, `real_songjin_general_death_winbonus_closes_mission_and_rewards_only_winners`, `listen::tests::songjin_general_death_rewards_both_winning_players_over_real_scripts`, `songjin_winbonus_tie_picks_newest_added_top_killer_like_cpp_get_next_player`, drop/pool/shop/potion tests xanh.
- Không nạp map, không sửa script/header Tống Kim, không chạm client, không đổi schema DB (giữ v6), không đổi M-mgr3/OpenMission/pending_warp/tick/potion.

Commit local-only, chưa push.

## M-songjin3 — lịch tự mở/đóng trận Tống Kim (scheduler toàn cục + SubWorldID2Idx/GlbValue/PMParam/RunMission)

### Kiểm kê cơ chế lịch gốc (chỉ đọc server1 + C++ `original-jxonline-minhphung`)

- **Script mở trận**: `server clone/server1/script/missions/宋金战场pk战/定时任务触发.lua` (ISO/GBK, CRLF, 10 dòng; không `Include`): dòng 1 `GLB_BATTLESTATE = 30`; dòng 2 `function main()`; dòng 3 `SetGlbValue(GLB_BATTLESTATE, 0)` (comment Hán: đặt cờ 宋金战役); dòng 4 `idx = SubWorldID2Idx(44)`; dòng 5-7 nếu `idx == -1` return; dòng 8 `SubWorld = idx`; dòng 9 `OpenMission(1)`.
- **Engine gọi script này**: bản nguồn `original-jxonline-minhphung` không có `SystemTimeTask`, nhưng binary server1 (`server clone/server1/jx_linux_y`, ELF 32-bit có debug symbols, chỉ đọc tĩnh không chạy) có đúng cơ chế:
  - `InitSystemTimeTask()` (`0x08067360`): đọc `\settings\systemtimetask.txt` (chuỗi tại `0x824ad87`), cột `HOUR` (`0x824adbb`), `MIN` (`0x8259670`), `SCRIPT` (`KTabFile::GetString`); gọi `GetIntervalTime(nowHour, nowMin, HOUR, MIN)` (`0x08112240`: nếu giờ đích > hiện tại thì `(dh*60+dm)`, nếu đã qua thì cộng 1440 phút `0x5a0`, nếu bằng nhau trả 0); chọn dòng có khoảng chờ nhỏ nhất (dòng đầu thắng khi bằng), lưu `g_nCurrentTimeTaskIndex` (`0x9470020`) và `g_ulNextSytemTimeTaskFrameTime = interval * 0x438` (`1080` frame = 18 fps × 60 giây, `0x9470024`).
  - `KSubWorldSet::MainLoop()` (`0x081110e0`): ở `0x0811119c` so frame counter `0x9467b00` với deadline `0x9470024`; tới hạn thì đọc lại cột `SCRIPT` của dòng hiện tại, gọi `g_ExecuteScript(script, "main", "")` (`0x081129a0`, hàm `main` tại `0x82657e5`), rồi `g_GetNextSystemTimeTask()` (`0x08112c90`) tính khoảng chờ kế tiếp và đặt lại deadline. Không đọc cột `d` hay `DESC`: lịch lặp **hàng ngày theo giờ:phút**, không lọc thứ. Nhiều dòng cùng `HOUR`/`MIN` đều chạy (lượt kế tiếp có interval 0).
  - Dữ liệu server1: `server clone/server1/settings/systemtimetask.txt` chỉ có header 24 byte (`HOUR MIN SCRIPT d DESC`), **không có dòng nào**; `Client_VLTK/settings/systemtimetask.txt` 1334 byte chỉ có 24 dòng `fldmap_boat1.lua` theo giờ (0:00..23:07). Không tìm thấy dòng nào trỏ `定时任务触发.lua` trong toàn bộ server1/Client (kể cả Logs: script chỉ được nạp lúc boot, chưa từng chạy trong log). Vì vậy lát này thêm file repo `data/server/settings/systemtimetask.txt` (GBK, CRLF) với 1 dòng mặc định **`20 0 \script\missions\宋金战场pk战\定时任务触发.lua`** (mốc tối phổ biến của Tống Kim, khớp vòng đời 30 phút báo danh + 60 phút giao chiến → 21:30; cấu hình lại bằng file, không sửa code). Không thêm dòng nào khác.
- **Vòng đời mở/đóng trong script gốc**:
  - `宋金战场pk大战.lua` server1: `InitMission` dòng 5 `StartMissionTimer(1,4,TIMER_1)` (`TIMER_1=20*18=360` frame=20s, header dòng 4), dòng 6 `SetMissionV(1,1)`, dòng 7 `SetMissionV(MS_KEY, random(100000))`, dòng 8 `RevivalAllNpc`. `RunMission` dòng 11-29: dòng 12 `SetMissionV(1,2)`, vòng `GetNextPlayer` đặt `SetFightState(1)`, dòng 29 `StartMissionTimer(1,5,TIMER_2)` (`TIMER_2=3600*18=64800` frame=60 phút, header dòng 5); `EndMission` dòng 32-41: reset `SetMissionV(1..20,0)`, `StopMissionTimer(1,4)`, `StopMissionTimer(1,5)`, `GameOver()`. Header dòng 41 `GO_TIME = 1800*18/360 = 90` tick 20s (30 phút báo danh), dòng 42-43 `SHOWKINGTIME1=180`, `SHOWKINGTIME2=210`.
  - `宋金战场消息触发器.lua` server1 (TimerTask id 4) dòng 3-5: `timestate=GetMissionV(MS_STATE)`, `V=GetMissionV(MS_NEWSVALUE)`, tăng `V+1`; state 1 → `ReportMemberState(V)`; state 2 → `ReportBattle(V)` + nhánh `ShowTheKing` (dòng 14-77); state 3 → `Msg2MSAll` + `StopMissionTimer(1,1)`. `ReportMemberState` dòng 88-102: khi `V == GO_TIME` (lần callback thứ 91 do script lấy `V` cũ trước khi tăng: V=0..89, lần 91 có V=90) → nếu `GetMSPlayerCount(1,1) <= 10 or GetMSPlayerCount(1,2) <= 10` thì `AddGlobalCountNews` + `GiveBackBonus()` + `CloseMission(1)` (hủy trận sau ~30 phút 20 giây); ngược lại `AddGlobalCountNews`, `WriteLog`, `Msg2MSAll`, `RunMission(1)` (bắt đầu giao chiến, dòng 99) → timer 5 chạy `赛程总时间触发器.lua` (dòng 2-13: state≠0 → `Msg2MSAll`, `SetMissionV(MS_STATE,3)`, `CloseMission(1)`) sau 60 phút nữa (tổng ~90 phút 20 giây từ mốc mở).
  - `CloseMission(1)` (`ScriptFuns.cpp:3945-3968`) chạy `EndMission` của script mission **trước**, rồi `StopMission`, rồi gỡ mission; `EndMission` gọi `GameOver()` của header (`宋金战场头文件.lua:65-97`): phe Kim (group 2) `SetRevPos(100,45)` + `NewWorld(44,1585,3215)`, phe Tống (group 1) `SetRevPos(78,33)` + `NewWorld(44,886,4499)`, `SetTaskTemp(200,0)`, `SetLogoutRV(0)`, `SetFightState(0)`, `SetCurCamp(camp)`.
  - `TimerTask.txt` repo id 4 `宋金战场消息触发器.lua`, id 5 `赛程总时间触发器.lua`; script mission id 1 `settings/task/missions.txt` → `宋金战场pk大战.lua`.
- **Hàm Lua script mở/đóng gọi**: `SetGlbValue`, `SubWorldID2Idx`, `OpenMission`, `GetMissionV/SetMissionV`, `GetMSPlayerCount`, `AddGlobalCountNews`, `CloseMission`, `RunMission`, `Msg2MSAll`, `GetMinAndSec`, `floor/mod`, `GetMSRestTime`, `GetNextPlayer`, `SetFightState`, `StartMissionTimer/StopMissionTimer`, `SetPos/SetRevPos/SetLogoutRV/SetTaskTemp/SetCurCamp/GetCamp/NewWorld`; riêng `宋金战场消息触发器.lua` còn `ShowTheKing` (header server1), `GiveBackBonus` (header server1), `WriteLog` (engine) — header/engine repo chưa có nên cắt (xem phần port script). `主角死亡*.lua` (được header server1 `SetDeathScript` gắn) gọi thêm `NpcIdx2PIdx`, `GetPMParam/SetPMParam`, `GetTask/SetTask` — chưa port ở M-songjin3; **Cập nhật M-songjin4:** đã port 2 script + cài `SetDeathScript`/`NpcIdx2PIdx`/hook death (xem cuối file).
- **Kiểm kê task lịch khác**: cơ chế `systemtimetask.txt` là bảng chung `HOUR MIN SCRIPT` chạy `main()` cho mọi script; dữ liệu server1 rỗng (0 dòng), dữ liệu Client_VLTK có đúng 24 dòng thuyền Phong Lăng Độ (`fldmap_boat1.lua`, các giờ 0..23) — không nằm trong repo và không phải Tống Kim; các mission khác (BW, HS, citywar, …) tự gọi `OpenMission` từ script/timer riêng, không có dòng `systemtimetask` nào trong server1/Client. Bảng `TimerTask.txt` là hệ khác (timer gắn mission/role qua `SetTimer`: repo 7 dòng, server1 114 dòng; chỉ id 4 = `宋金战场消息触发器.lua` và id 5 = `赛程总时间触发器.lua` thuộc vòng đời Tống Kim, đã chạy sẵn trước lát này). Phạm vi tối thiểu lát này: chỉ port scheduler + dòng Tống Kim; thuyền Phong Lăng Độ và toàn bộ task lịch khác để backlog tường minh (không nạp script khác).

### API nền đã cài + đối chiếu C++ gốc

| API | Bằng chứng gốc | Ngữ nghĩa đã chốt | Rust (M-songjin3) |
|---|---|---|---|
| `SubWorldID2Idx(worldID)` | `ScriptFuns.cpp:214-226` (`LuaSubWorldIDToIndex`), đăng ký `:5028`; `KSubWorldSet.cpp:25-33` (`SearchWorld` quét slot 0..MAX_SUBWORLD-1 trả index slot, miss `-1`); `KSubWorldSet.cpp:43-64` (`Load` slot `World%02d=%d`, `SubWorld[i].m_nIndex=i`); `WorldSet.ini` repo `World60=44` | trả **slot index 0-based** trong `WorldSet.ini` (44→60, 20→0), thiếu arg/không có → `-1`; lỗi tham số thành 0 → tìm id 0 | `cb_sub_world_id_to_idx`; `PlayerTables` nạp `world_slot_by_id`/`world_id_by_slot` từ `maps/WorldSet.ini` (`player.rs`); map world44 slot60, world20 slot0, 9999/không arg `-1` |
| `SetGlbValue(idx, val)` / `GetGlbValue(idx)` | Nguồn `original-jxonline-minhphung` **không có binding Lua** (`ScriptFuns.cpp` chỉ có `g_TaskGlobalValue` nội bộ); binary server1 có `LuaGetGlobalValue` `0x08116b70`, `LuaSetGlobalValue` `0x08116bf0`, tên Lua `GetGlbValue`/`SetGlbValue` (strings); disasm: Get cần ≥1 arg trả `g_TaskGlobalValue[idx-1]`, idx>5000→0; Set cần ≥2 arg, idx>5000 bỏ qua; `g_TaskGlobalValue[5000]` `KPlayerTask.h:19-20`, `KPlayerTask.cpp:14`, reset `KCore.cpp:211` | bảng int toàn server, index **1-based** 1..5000 (idx 1 = phần tử 0), mặc định 0; thiếu arg/Get→0; Set thiếu value/ngoài khoảng→no-op; `GLB_BATTLESTATE=30` là hằng trong script | `cb_get_glb_value`/`cb_set_glb_value`; lưu `MissionState.global_values: HashMap<i32,i32>` (cô lập theo `World`/test, cùng vòng đời process như C++); biên 1..5000 (chặn ≤0 thay vì OOB như C++, ghi rõ); test `global_values_are_one_based_bounded_and_isolated_per_mission_state` |
| `GetPMParam(missionId, dataIdx, paramId)` / `SetPMParam(missionId, dataIdx, paramId, value)` | `ScriptFuns.cpp:4400-4462` (`LuaSetMissionPlayerParam`: argc<4 return 0; `LuaGetMissionPlayerParam`: argc<3 trả 0; kiểm `missionId<0 || dataIdx<0 || paramId>2`; `paramId==1`→Param1 ngược lại Param2); đăng ký `:5158-5159`; struct `KMission.h:30-37` `m_nParam1/m_nParam2`; `_KMissionPlayerArray` `:41-92` (`GetParam1/2` trả 0 nếu `ulIndex >= ulSize`; `SetParam1/2` false nếu >=ulSize); `MAX_PLAYER=1200` `KPlayerDef.h:19`; `AddPlayer` `KMission.h:320-344` khởi tạo param1/2 = 0; `StopMission` `:288-294` `Clear()` player array; `CloseMission` `ScriptFuns.cpp:3945-3968` chạy `EndMission` rồi gỡ mission | lưu theo **từng mission + dataIndex slot** (kể cả slot 0..1199 kể cả chưa có player như mảng C++), mặc định 0; Set/Get mission không tồn tại → no-op/0; dataIdx ngoài 0..1199 hoặc paramId>2 → no-op/0; `paramId==1` là param1, mọi `paramId<=2` khác (kể cả âm) là param2 đúng C++; AddPlayer reset slot về 0; CloseMission/EndMission gỡ mission xóa toàn bộ params; `dataIndex` lấy từ `PIdx2MSDIdx` | `Mission.player_params: HashMap<i32,[i32;2]>` + `MissionState::get_player_param/set_player_param`; callback `cb_get_pm_param/cb_set_pm_param`; test `mission_player_params_match_km_mission_bounds_and_clear_with_mission` (mặc định, index -1/1200, paramId 3, thiếu arg, paramId -1→param2, index 0, AddPlayer reset, CloseMission xóa, mở lại sạch) |
| `RunMission(missionId)` | `ScriptFuns.cpp:3915-3942` (`LuaRunMission`), đăng ký `:5141`; binary server1 `LuaRunMission` `0x0814a840` (giống `LuaInitMission` `0x08146490`) **bỏ kiểm tra `GetPlayerIndex`** so với nguồn, chỉ cần world (global `SubWorld`) + mission tồn tại, chạy hook `RunMission` của script trong `missions.txt` | cần arg missionId≥0; mission phải tồn tại trong world hiện tại; chạy script mission hook `RunMission` (không tạo mission nếu thiếu); gọi được từ mission timer không có player | `cb_run_mission` + đăng ký `RunMission`; `resolve_mission_world` đọc global Lua `SubWorld` (slot→world id) fallback `ctx.mission_world`; test `run_mission_callback_executes_the_mission_scripts_run_hook` và test lịch đầy đủ |
| `OpenMission(missionId)` (vá thêm) | `ScriptFuns.cpp:3875-3915`; binary server1 `LuaInitMission` `0x08146490` không đòi `PlayerIndex`, đọc `GetSubWorldIndex` từ global `SubWorld`; guard trùng đã có từ M-songjin-fix | scheduler chạy không có player: `定时任务触发` gán `SubWorld=60` rồi `OpenMission(1)` phải mở mission ở world 44 (không phải world 0 của context giả); guard trùng giữ nguyên | `cb_open_mission` dùng `resolve_mission_world` (global `SubWorld` → `world_id_by_slot[60]=44`, fallback `mission_world`), tạm đổi `ctx.mission_world` sang world đích khi chạy `InitMission` rồi khôi phục; không đổi guard/OpenMission dup |

### Scheduler Rust

- File mới `bins/gameserver/src/system_time_task.rs`: `SystemTimeSchedule::load(root)` đọc `\settings\systemtimetask.txt` (`TabFile`, cột `HOUR`/`MIN`/`SCRIPT`, bỏ `d`/`DESC`, validate 0..23/0..59, script rỗng bỏ). Trạng thái lịch neo theo **giờ tường**: `LocalClock { day: i64, minute: i32 }`, `day = tm_year*366 + tm_yday` (ngày tuyệt đối theo localtime), `minute = hour*60+min`; production `local_clock()` đọc `libc::time` + `localtime_r`. `reset(clock)` đánh dấu các dòng đã qua phút hẹn trong ngày (`task.minute < now.minute` → chờ mai; đúng phút → tới hạn ngay như `GetIntervalTime` trả 0); `take_due(clock)` trả mọi dòng chưa chạy hôm nay có `now_minute >= task.minute` (sort theo phút rồi thứ tự dòng; nhiều dòng cùng phút giữ thứ tự dòng), rồi đặt `handled_day[index] = Some(day)` → **mỗi dòng đúng 1 lần/ngày theo giờ tường**, không deadline frame, không reschedule từ phút lúc tick. (Bản đầu M-songjin3 `75586c6e0` dùng deadline frame `FRAMES_PER_MINUTE=1080`, trộn đồng hồ frame với phút tường — lỗi đã sửa ở M-songjin3-fix, xem mục dưới.)
- `listen.rs`: `World` thêm `time_tasks: Mutex<SystemTimeSchedule>`, `sim_minute: AtomicI32` (-1 → dùng `local_clock()`), `sim_day: AtomicI64` (ngày giả lập test). `serve` nạp schedule lúc boot (`reset(local_clock())`); `tick_system_time_tasks(&world, &mut accounts, now)` mỗi frame lock schedule, `world_clock(...)` lấy `LocalClock` (giả lập nếu `sim_minute >= 0`, ngược lại giờ thật), `is_due(clock)`/`take_due(clock)` theo phút tường + ngày; tới hạn chạy `run_script_with_env` chế độ global (`player.name=""`, `world=0`, không `PlayerIndex`; mission world lấy từ `SubWorld` global), sau đó áp `apply_target_writes`/`apply_world_effects` (vd `RevivalAllNpc` world 44)/`deliver_mission_messages`/`deliver_global_news`. Không thay đổi nhịp tick `TICK=55ms`, không đổi `tick_role_timers`/`tick_mission_timers`/`pending_warp`/OpenMission guard/tick/potion/AddItem.
- State toàn cục (`global_values`, `time_tasks`) nằm trong `MissionState`/`World`; mỗi `World` test tách riêng; test scheduler dùng `LocalClock{day,minute}` (không sleep/clock thật), e2e đặt `sim_day`/`sim_minute`. `tests/protocol_persistence` vẫn chạy server thật (clock thật ngoài 20:00 không mở).

### Script đã port / sửa dữ liệu

- `data/server/script/missions/宋金战场pk战/定时任务触发.lua` (mới, UTF-8+BOM, CRLF): giải GBK comment Hán, giữ nguyên logic 9 dòng (SetGlbValue/SubWorldID2Idx/OpenMission).
- `data/server/script/missions/宋金战场pk战/宋金战场消息触发器.lua` (thay bản cũ trong repo bằng bản server1, UTF-8+BOM, CRLF): comment/code ngoài chuỗi giải GBK (chữ Hán), chuỗi trong `"…"` giải TCVN3→UTF-8 bằng đúng bảng `TCVN3_TABLE` (đã kiểm 0 byte lạ); `Include("\\script\\missions\\宋金战场PK战\\宋金战场头文件.lua")` → `Include("宋金战场头文件.lua")`. Cắt tường minh (có comment `[M-songjin3 cut]` tại chỗ): khối `ShowTheKing`/`SHOWKINGTIME1`/`SHOWKINGTIME2` (server1 dòng 13-77, header repo không có `ShowTheKing`/`HideNpc`), `GiveBackBonus()` (dòng 91, header repo không có hàm — hoàn phí đăng ký backlog), `WriteLog(logstr)` (dòng 97, engine repo chưa đăng ký API — log backlog). Giữ nguyên vòng đời: state 1 báo danh, GO_TIME `<=10 → CloseMission(1)`, `>10 → Msg2MSAll + RunMission(1)`, state 2 report, state 3 stop timer 1.
- Không sửa `宋金战场pk大战.lua`/`赛程总时间触发器.lua` cũ trong repo (đã đủ hook `InitMission`/`RunMission`/`EndMission`/OnTimer close; bản server1 mới chỉ khác thêm `HideNpc`/thông báo/`SetPKFlag`/death script/thời lượng — backlog). Không sửa `宋金战场头文件.lua`, 14 script M-songjin và không sửa settings gốc khác; không nạp map mới, không chạm client. **Cập nhật M-songjin4:** chỉ khôi phục đúng 4 dòng `SetDeathScript` của server1 trong `宋金战场头文件.lua` (`GameOver` xóa, `SJ_JoinS/J` đăng ký), không sửa gì khác của header/14 script.
- `data/server/settings/systemtimetask.txt` (mới, GBK CRLF): header + `20 0 \script\missions\宋金战场pk战\定时任务触发.lua` + DESC; `d` để trống vì engine gốc không đọc.

### Hành vi mốc giờ đã chốt

- Hằng ngày (không lọc thứ) theo `systemtimetask.txt` (mặc định 20:00:00 server time): trước 20:00 không mở mission; tới 20:00 `main()` của `定时任务触发.lua` chạy: `SetGlbValue(30, 0)`, `SubWorldID2Idx(44)=60`, `SubWorld=60`, `OpenMission(1)` → tạo mission 44/1, chạy `InitMission` thật (V1=1, MS_KEY random, timer 4 interval 360 deadline mở+360, `RevivalAllNpc` world 44); trong cùng ngày không chạy lại do scheduler nhớ `handled_day` (đúng 1 lần/ngày theo giờ tường) và guard OpenMission trùng.
- Báo danh 30 phút: timer 4 (20s) chạy `宋金战场消息触发器.lua`; callback thứ 91 (V cũ = GO_TIME=90, ~30 phút 20 giây sau mở) kiểm `GetMSPlayerCount`:
  - nếu một phe ≤10: `AddGlobalCountNews` thông báo hủy + `CloseMission(1)` → `EndMission` (reset V1..6, stop timer 4/5) → `GameOver` warp phe Tống bằng `NewWorld(44,886,4499)` → toạ độ engine `(44,28352,143968)`, phe Kim bằng `NewWorld(44,1585,3215)` → `(44,50720,102880)`, `SetRevPos(78,33)/(100,45)`, `cur_camp = camp` cũ, `task_temp 200=0`, `logout_rv/fight_state=0`.
  - nếu cả hai phe >10: `RunMission(1)` → `SetMissionV(1,2)`, `SetFightState(1)` cho thành viên, `StartMissionTimer(1,5,TIMER_2)` (60 phút) → timer 5 chạy `赛程总时间触发器.lua` → `Msg2MSAll`, `SetMissionV(MS_STATE,3)`, `CloseMission(1)` → cùng đường `EndMission`/`GameOver` (~90 phút 20 giây sau mở). `ShowTheKing`/mốc 180/210 bị cắt (backlog); đại tướng chết vẫn đóng sớm + `WinBonus` như M-songjin2/M-additem-args.

### Test chứng minh

- (a) API nền:
  - `system_time_task::tests` 10 test: các test cũ (fire đúng mốc/không sớm hơn, qua ngày/đúng phút lúc boot, nhiều dòng cùng phút theo thứ tự dòng 1 lần/ngày, file thật có dòng 20:00 `定时任务触发.lua`) đổi phần tiêm clock sang `LocalClock{day,minute}`; test mới `wall_clock_fires_at_20_00_without_early_fire_and_only_once_through_day`, `simulated_tick_rates_do_not_fire_early_or_refire` (tick 30/55/70ms mô phỏng 19:00:37→21:05), `fires_again_exactly_once_on_next_day_at_20_00`, `late_tick_past_scheduled_minute_fires_late_once_on_same_day`, `boot_after_scheduled_minute_waits_until_tomorrow`, `midnight_rollover_fires_zero_hour_task_once`.
  - `lua_vm::tests::sub_world_id_to_idx_uses_worldset_slots_and_missing_is_minus_one`: 44→60, 20→0, 53→1, 9999→-1, không arg→-1.
  - `lua_vm::tests::global_values_are_one_based_bounded_and_isolated_per_mission_state`: ghi/đọc 1, 5000, chặn 0/5001, Set thiếu value no-op, Get thiếu arg 0, `MissionState` mới mặc định 0.
  - `lua_vm::tests::mission_player_params_match_km_mission_bounds_and_clear_with_mission`: mặc định 0; ghi/đọc param1/param2 slot 1,0; mission không tồn tại no-op; index -1/1200 bỏ; paramId 3 bỏ; paramId -1 ghi param2 đúng C++; thiếu arg 0; AddPlayer reset slot; CloseMission (`EndMission`) xóa; OpenMission lại sạch.
  - `lua_vm::tests::run_mission_callback_executes_the_mission_scripts_run_hook`: `RunMission(1)` không tạo mission thiếu; có mission thì chạy hook `RunMission` (V2 0→77).
- (b) Trận tự mở/đóng theo giờ: `listen::tests::songjin_system_time_task_opens_at_20_00_and_battle_timer_closes_with_game_over_warp`: world 44 thật (1177 cells, không nạp giả), clock giả lập `LocalClock{day:7, minute:19:00}` qua `sim_day`/`sim_minute`, schedule `reset(LocalClock{day:7,minute:19:00})`; frame `open_frame = 60*1080 = 64800` vẫn là mốc frame cho timer mission 4 (cơ chế timer frame giữ nguyên, không đổi); frame 64799 clock 19:59 không mở, global 30 vẫn 5; frame 64800 clock 20:00 chạy thật `定时任务触发.lua`: mission 44/1 có V1=1, MS_KEY>0, timer4 `(360, 65160)`, global30 về 0; frame 64801 cùng phút 20:00 không chạy lại (key giữ nguyên); 2 role online vào mission qua header thật `SJ_JoinS`/`SJ_JoinJ` (group 1/2, rev `(44,49)/(44,50)`) + thêm 10 record mỗi phe để đủ >10; 271 bước timer 20s (clock tiến 20:00→21:30): bước 91 state=2, timer5 armed, `fight_state=1` cả 2 role (RunMission thật); bước 271 `赛程总时间触发器` chạy `CloseMission`/`EndMission`/`GameOver`: mission 44/1 mất, role Tống `(44,28352,143968)` `cur_camp=3` (camp cũ) `rev=(78,33)` `tasktemp200=0`, role Kim `(44,50720,102880)` `cur_camp=4` `rev=(100,45)`, `logout_rv/fight_state=0`, store trong bộ nhớ (InMemoryStore) khớp vị trí/camp/rev, role ngoài (world 53) không đổi; tick scheduler sau đó (21:30 cùng ngày) không mở lại. Nhánh `<=10` đóng sớm ở callback GO_TIME cùng cơ chế `CloseMission(1)` (cùng script đã chạy nhánh `GiveBackBonus` bị cắt; test chính dùng nhánh >10).
- (c) Hồi quy: sửa 2 kỳ vọng cũ có lý do khi thay `宋金战场消息触发器.lua` bằng bản server1: `lua_vm::tests::real_songjin_mission_scripts_run_without_lua_failures` (copy header thật thay header stub; timer4 `(360,460)`, timer5 `(64800,64920)`; report báo danh dùng `global_news` thay `mission_messages`; `EndMission` gọi Lua `GameOver` không tự close nên test gọi `missions.close_mission` sau EndMission để mô phỏng engine `LuaCloseMission`), `listen::tests::songjin_signup_heads_accept_players_over_protocol_and_report_timer_runs` (ReportMemberState phát `AddGlobalCountNews` chứa "Tống Kim"/"3000" thay chuỗi đếm "2, 1" cũ). Toàn bộ test songjin còn lại (boot/region/signup/close/OpenMission dup/WinBonus/AddItem/revive 2×2) và M-mgr/M-mgr3/timer/wine-quest task 13/talker 8 thành + hub xanh nguyên văn.
- (d) Cô lập: `global_values`/`missions`/`time_tasks` nằm trong `MissionState`/`World` (mỗi `test_world()` tạo mới), test không dùng biến tĩnh/env; schedule test tự `reset(LocalClock)`; `test_world` không gọi scheduler trong các test cũ.
- Kết quả: `cargo test -q --workspace` → client 97 passed; gameserver 281 passed + 16 integration passed; crate còn lại 7+2+1+14+10 passed; 0 failed. Gate `~/harness/gates/verify.sh .` PASS (chạy ở bước riêng).

### Backlog tường minh còn lại

- Task lịch khác ngoài Tống Kim: scheduler đã tổng quát (`HOUR MIN SCRIPT`, chạy `main()`), nhưng chỉ thêm dòng Tống Kim 20:00; 24 dòng `Client_VLTK/settings/systemtimetask.txt` (thuyền Phong Lăng Độ `fldmap_boat1.lua`) và các hệ mission lịch khác (BW/HS/citywar/olympiad…) chưa port/nạp dữ liệu.
- Bản server1 mới của `宋金战场pk大战.lua`/`宋金战场消息触发器.lua`/`赛程总时间触发器.lua` còn phần chưa port: `ShowTheKing`/`SHOWKINGTIME1/2` + `HideNpc` (triệu hồi đại tướng theo mốc 180/210), `GiveBackBonus` (hoàn phí khi hủy trận), `WriteLog`, `SetPKFlag`/`ForbidChangePK`/`SetTempRevPos`/`SetCreateTeam`/`SetPunish`/`LeaveTeam`/`AddGlobalCountNews` trong `InitMission` — header/engine repo chưa có các API này; không đổi logic mở/đóng trận. **Cập nhật M-songjin4:** `SetDeathScript` đã cài/khôi phục và 2 script `主角死亡*.lua` đã port; các API khác trong danh sách này vẫn backlog.
- `主角死亡.lua`/`主角死亡1.lua` (đếm PK chết người chơi, `CheckShowKing`, `GetPMParam/SetPMParam` param1): API `GetPMParam`/`SetPMParam` đã sẵn sàng, nhưng script chưa port được vì repo chưa có `SetDeathScript` (header đã cắt), `NpcIdx2PIdx` và hook chết theo `PlayerIndex` trong combat; vẫn backlog ở M-songjin3. **Cập nhật M-songjin4:** đã port đủ 2 script, cài `SetDeathScript`/`NpcIdx2PIdx`/hook chết trước revive, khôi phục 4 dòng header; xem mục M-songjin4 cuối file.
- Lịch gốc `systemtimetask.txt` của server1 rỗng nên mốc 20:00 là lựa chọn tài liệu hóa (không có bằng chứng giờ trong server1/Client); nếu muốn nhiều khung giờ/thứ cần bổ sung dữ liệu (engine gốc không lọc thứ, cột `d` bị bỏ qua).
- `d`/`DESC` không dùng; `GetGlbValue/SetGlbValue` không persist DB (giống `g_TaskGlobalValue` trong RAM gốc) và chặn index ≤0 thay vì đọc OOB như C++ (đã nêu ở bảng).
- Client đồ họa chưa chạy kiểm lại Tống Kim (như M-songjin/2).

## M-songjin3-fix — neo scheduler theo giờ tường + nhớ ngày đã chạy (đóng lỗi trộn frame/phút)

### Lỗi thật ở bản trước (`75586c6e0`)

- `listen.rs` `TICK = Duration::from_millis(1000 / 18)` (55ms, thực tế ~18,18fps cộng thời gian xử lý) nhưng `system_time_task.rs` tính deadline bằng `FRAMES_PER_MINUTE=1080` giả định đúng 18fps và `listen.rs` boot gọi `reset(local_minute_of_day(), 0)`: deadline frame neo từ phút tường lúc boot, uptime dài → frame trôi khỏi giờ tường (boot 00:00 có thể mở trận sớm ~10-12 phút, ~19:48-19:50 thay vì 20:00).
- Nghiêm trọng hơn: `take_due` tính lại deadline kế tiếp từ `now_minute` tại lúc frame deadline tới, không neo vào `due_minute`/giờ tường. Boot 19:00 tick 55ms: fire lần đầu ~19:59:2x (phút 1199), `interval_minutes(1199,1200)=1` → +1080 frame (~59,4s) → ~20:00:2x (phút 1200) chạy lại script mở trận lần 2 (script chạy 2-3 lần/ngày; `OpenMission` guard chỉ che mở lại mission, không che script chạy lại và trận có thể mở sớm).
- Test cũ không bắt được vì tiêm `sim_minute` + frame tuyệt đối (`reset(19*60,0)` + tick 64799/64800), `system_time_task::tests` chỉ test toán frame thuần, không test lệch frame/tường hay tick sớm hơn phút hẹn.

### Đã sửa (chỉ scheduler + test; không đổi script/data settings/6 API nền/nhịp tick/mission-timer/pending_warp/AddItem)

- `bins/gameserver/src/system_time_task.rs`: bỏ hoàn toàn deadline frame/`FRAMES_PER_MINUTE`; thay bằng `LocalClock { day, minute }`.
  - `local_clock()` production: `libc::time` + `localtime_r`; `day = tm_year*366 + tm_yday` (ngày tuyệt đối theo local time, tăng liên tục qua năm), `minute = tm_hour*60 + tm_min`.
  - `SystemTimeSchedule` giữ `tasks` + `handled_day: Vec<Option<i64>>` song song từng dòng. `reset(clock)` đánh dấu dòng có `task.minute < now.minute` là `Some(day)` (đã qua hôm nay, chờ mai), dòng đúng phút hoặc chưa tới mốc để trống (đúng phút tại boot sẽ tới hạn ngay như gốc `GetIntervalTime` trả 0). `take_due(clock)` lọc dòng `handled_day != Some(day)` và `now.minute >= task.minute`, sort `(minute_of_day, index)` (nhiều dòng cùng phút giữ thứ tự dòng), đánh dấu `Some(day)` rồi trả script — mỗi dòng chạy **đúng 1 lần/ngày theo giờ tường**, không phụ thuộc tick nhanh/chậm/trôi frame.
- `bins/gameserver/src/listen.rs`: `serve` boot `time_tasks.reset(local_clock())`; `World` thêm `sim_day: AtomicI64`, helper `world_clock(world)` trả `LocalClock` từ `(sim_day, sim_minute)` khi test giả lập hoặc `local_clock()` khi production; `tick_system_time_tasks` chỉ dùng `is_due(clock)`/`take_due(clock)` (bỏ `now_minute` lúc frame tới và bỏ deadline frame). Nhịp tick `TICK=55ms`, timer mission frame, pending_warp, AddItem, các API nền và script/data giữ nguyên.
- E2E đổi duy nhất phần tiêm clock: dùng `sim_day`/`sim_minute` + `reset(LocalClock{day:7,minute:19:00})` thay `reset(19*60,0)`, thay assertion `next_deadline()` bằng `is_due`/kiểm không refire; giữ nguyên mọi assertion mở/timer/đóng/warp phe/không mở lại.

### Hành vi đã chốt khi tick sớm/muộn/bỏ lỡ phút hẹn

- **Tick nhanh/sớm (30ms, 55ms, 70ms, lệch vài giây)**: chỉ fire khi `now.minute >= 20:00` của ngày hiện tại; không còn khái niệm fire sớm do frame trôi. `reset` đúng phút tại boot (minute == mốc) fire ngay tick đầu như `GetIntervalTime` trả 0; boot **sau** mốc (vd 20:01) chờ tới 20:00 ngày mai (`boot_after_scheduled_minute_waits_until_tomorrow`).
- **Tick trễ nhẹ / nhảy qua đúng phút hẹn trong cùng ngày** (vd 19:59 → 20:01 do trễ nặng): fire **muộn đúng 1 lần tại tick 20:01** rồi đánh dấu ngày, không lặp lại các tick sau. Căn cứ gốc: binary server1 `KSubWorldSet::MainLoop` (`0x0811119c`) kiểm frame counter `>= deadline` rồi chạy script một lần và gọi `g_GetNextSystemTimeTask`; deadline đã qua thì lần kiểm kế tiếp vẫn thỏa và chạy (không có nhánh hủy khi trễ), nên chạy bù muộn trong ngày ít nhất 1 lần là tương thích tinh thần deadline đã qua, trong khi bản Rust cũ chạy sai thành 2 lần. Hành vi này cố ý: trận 20:00 vẫn mở nếu tick trễ vài phút, và chỉ 1 lần/ngày.
- **Tick nhảy qua nhiều mốc trong cùng ngày** (nhiều dòng lịch khác giờ): các dòng đến hạn chưa chạy được trả theo thứ tự phút rồi thứ tự dòng, mỗi dòng 1 lần.
- **Bỏ lỡ cả ngày / ngủ qua nửa đêm**: không chạy bù cho ngày đã mất; sang ngày mới (kể cả cuộn 23:59→00:00, `midnight_rollover_fires_zero_hour_task_once`) chỉ chạy khi tới phút hẹn của ngày mới (hoặc muộn trong ngày mới nếu đã qua mốc); không lặp lại ngày cũ.
- **Script lỗi**: giữ nguyên `listen.rs` in stderr `system time task ...: ...` rồi bỏ qua script đó; scheduler đã đánh dấu ngày trước khi chạy script nên ngày hôm sau vẫn chạy lại bình thường (không kẹt lịch).

### Test chứng minh (a–f)

- (a)+(b) `system_time_task::tests::wall_clock_fires_at_20_00_without_early_fire_and_only_once_through_day`: quét từng phút 19:00→19:59 (lặp 2 tick/phút) không fire; 20:00 fire đúng script; lặp nhiều tick tại 20:00 và quét 20:01→23:59 không fire lại.
- (c) `system_time_task::tests::simulated_tick_rates_do_not_fire_early_or_refire`: mô phỏng thời gian trôi từ 19:00:37 với tick 30ms, 55ms, 70ms (không sleep, quy ms→`LocalClock`), mỗi nhịp gọi `take_due`; cả 3 nhịp fire đúng 1 lần, lần fire đầu có `minute >= 1200` (không sớm), đúng script; test `fires_at_daily_hour_and_does_not_fire_before_the_deadline` + `multiple_rows_at_the_same_minute_all_fire_in_row_order_once_per_day` cũng kiểm không refire cùng phút/qua ngày.
- (d) `fires_again_exactly_once_on_next_day_at_20_00`: ngày 5 fire 20:00 một lần, tới 23:59 không fire lại; ngày 6 00:00/19:59 không fire; ngày 6 20:00 fire lại đúng 1 lần; ngày 7 20:00 lại chạy.
- (e) `late_tick_past_scheduled_minute_fires_late_once_on_same_day` (19:59→20:01 fire muộn 1 lần tại 20:01, các tick 20:01/21:00/23:59 sau đó không fire, ngày mai 20:00 chạy lại) + `boot_after_scheduled_minute_waits_until_tomorrow` (boot 20:01 không chạy bù, chờ ngày mai 20:00) + `midnight_rollover_fires_zero_hour_task_once` (23:59→00:00 fire đúng 1 lần).
- (f) Giữ nguyên toàn bộ test cũ của 6 API nền/M-songjin/M-songjin2/M-mgr/M-mgr3/M-additem-args; e2e `listen::tests::songjin_system_time_task_opens_at_20_00_and_battle_timer_closes_with_game_over_warp` xanh, chỉ đổi phần tiêm clock (`sim_day`/`sim_minute`/`reset(LocalClock)`; chỉ thay assertion `next_deadline()` bằng `is_due`, không đổi ràng buộc mở/timer/đóng/warp phe hay nới assertion nào).

### Nit verifier đã đóng / còn

- Đã sửa câu báo cáo sai ở mục Test e2e M-songjin3: "DB lưu vị trí/camp/rev khớp" → "store trong bộ nhớ (InMemoryStore) khớp vị trí/camp/rev" (e2e dùng `InMemoryStore`; chưa thêm SqliteStore cho riêng e2e này vì SqliteStore đã có test relog/migrate riêng — không bắt buộc).
- Đã ghi 2 lệch nhỏ đã biết vào limitation dưới đây (không sửa vì ngoài phạm vi lát scheduler, không chạm 6 API nền):
  - `SubWorldID2Idx`: C++ `SearchWorld(0)` coi 0 là world id bình thường (có thể khớp slot mặc định id 0); Rust `load_world_slots` chỉ nạp `id > 0` nên `SubWorldID2Idx(0)` trả `-1` (arg thiếu cũng `-1`, như gốc).
  - `GetPMParam`/`SetPMParam` (và `PIdx2MSDIdx`): callback dùng `ctx.mission_world` thay vì đọc global `SubWorld` như C++ `GetSubWorldIndex`; đường mission timer/Tống Kim context đúng world mission nên không lệch, chỉ khác nếu script gọi API này cho mission ở world khác world context.

### Kiểm chứng

- `cargo test -q --workspace` PASS (client 97, gameserver 281 + 16 integration, crate khác 7+2+1+14+10; 0 failed); `~/harness/gates/verify.sh .` PASS ở bước riêng.

Commit local-only, chưa push.

## T2-sects — smoke hội thoại NPC 7 map nhà môn phái (13, 49, 103, 115, 131, 154, 183)

### Phạm vi và kiểm kê trước / sau

Quét toàn bộ `Region_S.dat` thật theo đúng `world::load_worlds` + `region::load_map` của engine (mỗi world 1 slot, mỗi map 1 thư mục Region_S chứa nhiều `v_<y>/<x>_Region_S.dat`; không bỏ sub-folder), lấy NPC `kind == 3` và script khác rỗng, dedup theo script path chữ thường, chạy `run_script("main", pv cũ)` với `grant_view(&tables, 0, 0)` đặt đúng world. Trước = HEAD `943d8568b`, trước mọi thay đổi. Nguyên nhân lỗi trước lát: toàn bộ 57/61 script chưa có file trong repo (4 script đã có sẵn là `emnpc09`, `trnpc02`, `路人_何人我`, `路人_小寒`). Không world nào có lỗi logic/Include sẵn trước port.

| World | Distinct script | OK `main` trước | File thiếu trước | OK `main` sau | Loại trừ tường minh |
|---|---:|---:|---:|---:|---|
| 13 Nga Mi (`西南北区\峨嵋派\峨嵋派`, 847 cells) | 11 | 1 | 10 | 11 | 0 |
| 49 Thiên Nhẫn (`中原北区\天忍教\天忍教室内3`, 94 cells) | 9 | 1 | 8 | 7 | 2 |
| 103 Thiếu Lâm (`中原北区\少林派\少林派`, 1108 cells) | 7 | 0 | 7 | 7 | 0 |
| 115 Cái Bang (`中原南区\丐帮\丐帮`, 660 cells) | 10 | 1 | 9 | 10 | 0 |
| 131 Côn Lôn (`西北北区\昆仑派\昆仑派`, 496 cells) | 11 | 1 | 10 | 11 | 0 |
| 154 Thúy Yên (`西南南区\翠烟门\翠烟`, 1097 cells) | 8 | 0 | 8 | 7 | 1 |
| 183 Ngũ Độc (`江南区\五毒教\五毒`, 1094 cells) | 5 | 0 | 5 | 5 | 0 |
| **Hợp 7 world** | **61** | **4** | **57** | **58** | **3** |

Trong toàn bộ test bao phủ (10 thành/thị trấn + 7 map phái): trước 376 distinct/373 chạy được; sau **437 distinct/431 chạy được** (3 đường dẫn loại trừ cũ + 3 mới). `NOT_YET_COVERED` khi đó còn **8 world**: 59, 61, 62, 81, 85, 86, 87, 91 (giữ nguyên ngoài phạm vi). **Cập nhật sau T2-rest:** 8 world này đã vào phạm vi, `NOT_YET_COVERED` rỗng; tổng trong phạm vi **463 distinct/456 chạy được** với 7 đường dẫn `NOT_YET_PORTED` (world 62 loại trừ script `twnpc10` theo đường dẫn). **Cập nhật sau M-talker-allworlds (cuối file):** mọi world nạp được có talker = **39 world, 517 distinct/510 chạy được**, **501** checked dialog/shop, 9 ngoại lệ no-dialog.

Lớp lỗi thứ hai sau khi port thô 57 file + 3 helper (chạy thử nhân vật mặc định): 51 OK, 10 lỗi — hook `findnpctask`/`allbrother_0801_*` (5: `emnpc11`, `峨嵋派_卖药的对话`, `天忍教帮助NPC`, `路人_佘三丈`, `路人_丘英`), hệ nhiệm vụ mới `nt_getTask`/`nt_getCamp` (2: `trnpc08`, `路人_郦秋水`), hệ sự kiện `tbVNG_LY2011` (1: `trnpc09`), `DailogClass`/`GetLastDiagNpc`/`GetLocalDate` (1: `路人_魏了翁`), `GetLastFactionNumber` + dailog (1: `翠烟卖武器`). Sau khi cắt hook/adapt tối thiểu và loại trừ 3 script hệ chưa cài: **58/61 chạy `main` OK**, cả 3 script loại trừ được test tường minh theo đường dẫn.

### File đã thêm (57 file Lua: 54 script NPC + 3 helper; UTF-8 + BOM, CRLF)

- **World 13 (10)**: `emnpc02/emnpc02.lua`, `emnpc03/emnpc03.lua`, `emnpc04/emnpc04.lua`, `emnpc05/emnpc05.lua`, `emnpc06/emnpc06.lua`, `emnpc11/emnpc11.lua`, `峨嵋派_卖兵器的对话.lua`, `峨嵋派_卖药的对话.lua`, `峨嵋派_卖装备的对话.lua`, `峨嵋派帮助NPC.lua` (file lưu theo server1 `峨嵋派帮助npc.lua`, DataRoot so khớp ASCII không phân biệt hoa thường).
- **World 49 (6)**: `trnpc05/trnpc05.lua`, `trnpc07/trnpc07.lua`, `天忍教_卖兵器的对话.lua`, `天忍教_卖药的对话.lua`, `天忍教_卖装备的对话.lua`, `天忍教帮助npc.lua`.
- **World 103 (7)**: `少林卖武器.lua`, `少林卖药品.lua`, `少林卖装备.lua`, `少林帮助NPC.lua`, `路人_澄心.lua`, `路人_玄觉.lua`, `路人_知客僧.lua`.
- **World 115 (9)**: `丐帮卖武器.lua`, `丐帮卖药品.lua`, `丐帮卖装备.lua`, `丐帮帮助NPC.lua`, `路人_丐帮弟子1.lua`, `路人_佘三丈.lua`, `路人_孟苍浪.lua`, `路人_罗匡生.lua`, `路人_魏了翁.lua`.
- **World 131 (10)**: `昆仑卖武器.lua`, `昆仑卖药品.lua`, `昆仑卖装备.lua`, `昆仑帮助NPC.lua`, `路人_丘英.lua`, `路人_叹息老人.lua`, `路人_朱缺.lua`, `路人_童夕颜.lua`, `路人_邵玉飞.lua`, `路人_鱼素真.lua`.
- **World 154 (7)**: `翠烟卖武器.lua`, `翠烟卖药品.lua`, `翠烟卖装备.lua`, `翠烟帮助NPC.lua`, `路人_春香婆婆.lua`, `路人_翠烟门弟子01.lua`, `路人_翠烟门弟子02.lua`.
- **World 183 (5)**: `五毒卖武器.lua`, `五毒卖药品.lua`, `五毒卖装备.lua`, `五毒帮助NPC.lua`, `路人_五毒弟子1.lua`.
- **Helper Include**: `data/server/script/Global/skills_table.lua` (port server1, được Include trực tiếp bởi 8 script), `data/server/script/Global/login_head.lua` (port, pure functions), `data/server/script/item/skillbook.lua` (port, bỏ `IncludeLib("SETTING")` bằng comment vì engine Rust không có `IncludeLib` và file không dùng hằng số SETTING). Tái dùng bản repo đã có: `Global/map_helper.lua`, `Global/repute_head.lua`.
- Không sửa `Region_S`, `NpcS`, `settings`, map, client, script ngoài 7 world này; file Lua repo 1198 → **1255** (boot `lua files 1255`).

### Cắt / adapt tối thiểu (có comment trong file)

| File / nhóm | Cắt hoặc đổi | Giữ lại |
|---|---|---|
| `emnpc11`, `峨嵋派_卖药的对话`, `天忍教帮助NPC`, `路人_佘三丈`, `路人_丘英` | Cắt `Include("findnpctask.lua")` + khối `if allbrother_0801_CheckIsDialog(...)` đầu `main` (hook sự kiện xuân 2008, cần `GetLocalDate` chưa cài) | toàn bộ thoại/nhiệm vụ gốc còn lại |
| `峨嵋派帮助NPC`, `天忍教帮助NPC`, `翠烟帮助NPC` | Cắt `Include("dragonfive.lua")` (hệ giáo dục tân thủ chưa cài) + bỏ option `Đối thoại với Long Ngũ /Uworld1000_word`, giảm số đếm `Say` tương ứng | toàn bộ menu trợ giúp khác |
| `峨嵋派帮助NPC`, `天忍教帮助NPC`, `丐帮帮助NPC`, `翠烟帮助NPC` | Bỏ option `Tìm hiểu võ nghệ bổn môn/skill_help` (hàm đã lược khỏi `map_helper.lua` repo, cần `GetLastFactionNumber`), giảm số đếm `Say` (6→5 hoặc 7→5/Long Ngũ) | các option còn lại |
| `翠烟卖武器.lua` | Cắt `Include g_task/g_dialog`, thay nhánh `DailogClass`/`G_TASK:OnMessage`/`GetLastDiagNpc`/`GetLocalDate`/`GetNpcName` bằng `Say` đúng nguyên văn tiêu đề + 2 option `Giao dịch/yes`, `Không giao dịch/no`; guard `GetLastFactionNumber and ...` | `Sale(66)`, nhánh ngoài phái |
| `路人_魏了翁.lua` | Cắt `Include g_task/g_dialog`; `Skill150Dialog(szTitle)` (bản gốc `DailogClass`/`G_TASK`/`GetLastDiagNpc`/`GetLocalDate`) đổi thành `Talk(1,"",szTitle)` giữ nguyên văn bản truyền vào | các nhánh nhiệm vụ 40 nguyên văn |
| 47 file trong 7 world | Đổi tên phái pinyin server1 trong `GetFaction()`/`~=` sang tên Hán repo (`emei`→`峨嵋派`, `tianren`→`天忍教`, `shaolin`→`少林派`, `gaibang`→`丐帮`, `kunlun`→`昆仑派`, `cuiyan`→`翠烟门`, `wudu`→`五毒教`, khớp `settings/faction/门派设定.ini` và tiền lệ T2-hub) | logic so sánh giữ nguyên |

### Hàm engine đã cài (đúng C++ gốc)

| Hàm | Bằng chứng C++ | Ngữ nghĩa Rust |
|---|---|---|
| `GetRepute()` | `server/LINUX/Engine/ScriptFuns.cpp:181` (`LuaGetRepute` trả `TASKVALUE_REPUTE`), đăng ký `:4990` | trả `player.stats.repute` cho caller (0 nếu không phải caller). Lệch lưu trữ có chủ ý: C++ đọc task value 100, Rust đọc cột `repute` schema v6 — cùng nguồn với `AddRepute`; repo hiện không có script `GetTask/SetTask(100)` nên không lệch runtime |
| `RestoreLife()` | `ScriptFuns.cpp:2669` (`LuaRestorePlayerLife` → `Npc::RestoreLife`) | `stats.life = life_max` cho caller |
| `RestoreMana()` | `ScriptFuns.cpp:2679` (`LuaRestorePlayerMana`) | `stats.mana = mana_max` |
| `RestoreStamina()` | `ScriptFuns.cpp:2689` (`LuaRestorePlayerStamina`) | `stats.stamina = stamina_max` |

Không thêm hàm ngoài 4 hàm trên. Test riêng: `lua_vm::tests::restore_life_mana_stamina_and_get_repute_follow_original_state` (đặt life/mana/stamina dưới max, repute=123, chạy script thật gọi 4 hàm, kiểm đầy max, output `123,1`, repute không đổi).

### Loại trừ tường minh trong test (`NOT_YET_PORTED`, file không có trong repo)

| Đường dẫn script | Lý do |
|---|---|
| `\script\中原北区\天忍教\天忍教室内3\npc\trnpc08\trnpc08.lua` | Tả Hộ pháp Thiên Nhẫn — `main` gọi hệ nhiệm vụ mới `newtask_head/lib_setmembertask/master/xiepai/maintask` + `Skill150Dialog` (`DailogClass/G_TASK/GetLastDiagNpc/GetLocalDate`); các hệ chưa cài, chưa port toàn bộ |
| `\script\中原北区\天忍教\天忍教室内3\npc\trnpc09\trnpc09.lua` | Giáo chủ Thiên Nhẫn — `Include` 5 hệ sự kiện lớn (`teachersday06_v`, `lv120skill`, `daiyitoushi`, `LunarYear2011`, `MUA2/tientruyen`) và dùng `tbVNG_LY2011`, `GetLastFactionNumber`, `GetTong`, `Describe`, `Add120SkillExp` chưa cài; không bịa stub |
| `\script\西南南区\翠烟门\翠烟门\npc\路人_郦秋水.lua` | Lệ Thu Thủy — `Include` hệ nhiệm vụ mới `newtask_head + master/zhongli/zhonglitasknpc`; `main` gọi `nt_getTask/nt_setTask`, nhánh quest dùng `Describe` chưa cài |

### Test

- `lua_vm::tests::t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` (mở rộng): bỏ 13/49/103/115/131/154/183 khỏi `NOT_YET_COVERED` (còn **8 world**), thêm 7 world vào `CITIES`; `NOT_YET_PORTED` thêm 3 đường dẫn trên kèm lý do (tự fail nếu file xuất hiện lại hoặc không còn NPC tham chiếu); khẳng định **437 distinct / 431 chạy được**; quét `Sale(<id>)` bắc cầu Include vẫn chỉ loại trừ `Sale(97)` chết, các shop mới của 7 map phái đều có hàng. Không hardcode danh sách script ngoài loại trừ. (Cập nhật sau T2-rest ở cuối file: `NOT_YET_COVERED` rỗng; `CITIES` thêm 59/61/62/81/85/86/87/91; khẳng định **463 distinct / 456 chạy được** với 7 đường dẫn `NOT_YET_PORTED`. **Cập nhật sau M-talker-allworlds (cuối file):** mọi world nạp được có talker = **39 world, 517 distinct/510 chạy được**, **501** checked dialog/shop, 9 ngoại lệ no-dialog.)
- `listen::tests::t2_sects_shaolin_skill_elder_talks_and_declines_over_protocol` (mới): NPC thật world 103 `\script\中原北区\少林派\少林派\npc\路人_玄觉.lua` (般若堂首座, tpl 71) từ `load_npcs_from_real_maps` + `npc_by_script_in`, nhân vật series 0 `faction="少林派"` lv30 task 7 = `30*256`; talk nhận đúng nội dung gốc đã port `Vừa lúc nãy có vị tăng nhân lại báo cáo, nói rằng phát hiện một số người lạ mặt đang có hành vi bí ẩn trong Thiết Tháp, ngươi đồng ý đến đó xem thử không?` (script port vốn tiếng Việt, không qua khoá overlay) với option `Đồng ý!`/`Ta còn có việc khác.`; `choose 1` trả `ok choose`, không fail/warp/shop, tiền/phái/task/túi/vị trí không đổi.
- `listen::tests::t2_sects_cuiyan_medicine_seller_talks_and_opens_shop_over_protocol` (mới): NPC thật world 154 `\script\西南南区\翠烟门\翠烟门\npc\翠烟卖药品.lua` (tpl 171) với `faction="翠烟门"`; talk nhận đúng câu gốc `Trang bị càng nhiều dược liệu quý thì càng có ích` + option `Giao dịch/Không giao dịch`; `choose 1` an toàn không mở shop/không đổi state; nói lại `choose 0` mở `shop 68`, `active_sale == Some(68)`, assert `!world.item_catalog.shop_goods(68).is_empty()` (theo T2-cities-fix2) và state/vị trí/tiền/túi không đổi.
- Hồi quy: toàn bộ test talker/recruiter/trainer map phái hiện có, test bao phủ 10 thành + hub, M-songjin3/M-mgr3/M-additem-args xanh; chỉ đổi số đếm test bao phủ 376/373 → 437/431 và `NOT_YET_COVERED` 15 → 8. `cargo test -q --workspace` PASS: client 97, gameserver 284 lib + 16 integration, other crates 7+2+1+14+10; 0 failed. Gate `~/harness/gates/verify.sh .` PASS (chạy ở bước riêng sau khi viết báo cáo).

Commit local-only, chưa push.

## T2-rest — smoke hội thoại NPC 8 world còn lại (59, 61, 62, 81, 85, 86, 87, 91)

### Phạm vi và kiểm kê trước / sau

Quét toàn bộ `Region_S.dat` thật theo đúng `world::load_worlds` + `region::load_map` của engine (mỗi world 1 slot, mỗi map 1 thư mục Region_S chứa nhiều `v_<y>/<x>_Region_S.dat`; không bỏ sub-folder), lấy NPC `kind == 3` và script khác rỗng, dedup theo script path chữ thường, chạy `run_script("main", pv cũ)` với `grant_view(&tables, 0, 0)` đặt đúng world. Trước = HEAD `6cefed64c`, trước mọi thay đổi. Cả 8 world đều có slot nạp được, có cell Region_S và có talker instance thật; không world nào thiếu talker hay không playable.

Lỗi trước lát (16/26 script): toàn bộ là lỗi file con Include tương đối `*_Default.lua`/`*_UTask_*.lua` nil vì parent script trong repo là bản 2003 cũ còn Include các file con không có trong repo lẫn server1; bản server1 (2003–2006) đã thay cấu trúc parent và không Include các file con đó. Không có file top-level thiếu, không có lỗi hàm engine chưa cài hay lỗi logic khác ở lớp trước. Vì vậy lát này thay 25 parent talker bằng bản server1 (không tự bịa file con) và loại trừ tường minh 1 script hệ sự kiện lớn.

| World | Distinct script | OK `main` trước | Lỗi trước (nguyên nhân) | OK `main` sau | Loại trừ tường minh |
|---|---:|---:|---|---:|---:|
| 59 Thiên Vương (`两湖区\天王帮\天王帮`, 440 cells) | 14 | 7 | 7 file con Include thiếu (parent 2003) | 14 | 0 |
| 61 Thiên Vương đại điện (`两湖区\天王帮\天王大殿`, 8 cells) | 1 | 0 | 1 file con Include thiếu (parent 2003) | 1 | 0 |
| 62 Thiên Vương tẩm cung (`两湖区\天王帮\寝宫`, 7 cells) | 1 | 0 | 1 file con Include thiếu (parent 2003) | 0 | 1 (`twnpc10`) |
| 81 Võ Đang (`中原南区\武当派\武当派`, 537 cells) | 6 | 3 | 3 file con Include thiếu (parent 2003) | 6 | 0 |
| 85 Võ Đang Thập Phương điện (`中原南区\武当派\十方殿`, 5 cells) | 1 | 0 | 1 file con Include thiếu (parent 2003) | 1 | 0 |
| 86 Võ Đang Phụ Mẫu điện (`中原南区\武当派\父母殿`, 6 cells) | 1 | 0 | 1 file con Include thiếu (parent 2003) | 1 | 0 |
| 87 Võ Đang Long Hổ điện (`中原南区\武当派\龙虎殿`, 5 cells) | 1 | 0 | 1 file con Include thiếu (parent 2003) | 1 | 0 |
| 91 động Kê Quán (`中原南区\伏牛山\鸡冠洞迷宫`, 225 cells) | 1 | 0 | 1 file con Include thiếu (parent 2003) | 1 | 0 |
| **Hợp 8 world** | **26** | **10** | **16** | **25** | **1** |

Trong toàn bộ test bao phủ lúc T2-rest (25 world trong `CITIES`): trước 437 distinct/431 chạy được (6 đường dẫn loại trừ); sau **463 distinct/456 chạy được** (7 đường dẫn loại trừ: 6 cũ + `twnpc10`). `NOT_YET_COVERED` rỗng (0 world). **Cập nhật sau M-talker-allworlds (mục cuối file):** bỏ phạm vi `CITIES` khỏi assertion; quét lại đúng theo code test trước sửa được **39 world nạp được có talker** (25 world `CITIES` + 14 world ngoài), **517 distinct / 510 chạy được** (7 `NOT_YET_PORTED`), **501** script phải ra dialog/shop, **9** ngoại lệ không thoại tường minh theo đường dẫn. Con số cũ 36 world/511/504/12 world ngoài/48 script thiếu sót do bỏ 6 script không có `function main` (4 script chết Tống Kim world 44 + 2 quái OnDeath world 69/79) khỏi kiểm kê và sai số world; bảng đính chính ở mục M-talker-allworlds.

### File đã port (25 script talker; UTF-8 + BOM, CRLF)

- **World 59 (14)**: `twnpc01/twnpc01.lua`, `twnpc03/twnpc03.lua`, `twnpc04/twnpc04.lua`, `twnpc06/twnpc06.lua`, `twnpc07/twnpc07.lua`, `twnpc08/twnpc08.lua`, `twnpc09/twnpc09.lua`, `天王帮_卖兵器的对话.lua`, `天王帮_卖药的对话.lua`, `天王帮_卖装备的对话.lua`, `天王帮_号令台帮众对话.lua`, `天王帮_大门帮众1对话.lua`, `天王帮_大门帮众2对话.lua`, `天王帮_码头帮众对话.lua`.
- **World 61 (1)**: `twnpc05/twnpc05.lua`.
- **World 81 (6)**: `wdnpc01/wdnpc01.lua`, `wdnpc03/wdnpc03.lua`, `wdnpc06/wdnpc06.lua`, `武当派_卖兵器的对话.lua`, `武当派_卖药的对话.lua`, `武当派_卖装备的对话.lua`.
- **World 85 (1)**: `wdnpc05/wdnpc05.lua`.
- **World 86 (1)**: `wdnpc04/wdnpc04.lua`.
- **World 87 (1)**: `wdnpc08/wdnpc08.lua`.
- **World 91 (1)**: `wdnpc07/wdnpc07.lua`.
- **Xoá file cũ hỏng của script loại trừ (1)**: `data/server/script/两湖区/天王帮/寝宫/npc/twnpc10/twnpc10.lua` (bản 2003 Include file con thiếu); file Lua `data/server/script` 1255 → **1254** (boot in `lua files 1254`); tính cả header ở gốc `data/server` là 1256 → 1255.
- Không thêm helper Include mới; tái dùng bản repo đã có `Global/skills_table.lua`, `Global/repute_head.lua`, `Global/TimerHead.lua`. Không sửa `Region_S`, `NpcS`, `settings`, map, client, script ngoài phạm vi 8 world (không nạp map mới; `wd_ontime.lua` trong world 85 cũng không đổi).

Giải mã 25 file từ server1 theo từng đoạn lexical, kiểm encoding thật từng file/đoạn: comment GB18030 strict được thì giữ chữ Hán, không được thì TCVN3; literal thoại TCVN3→Unicode theo `TCVN3_TABLE`, byte `0x85/0x93/0x94` theo cp1252 `…“”`; riêng 4 tiêu đề `«Đạo Đức Kinh»` ở `wdnpc03` có byte `0xAB/0xBB` trùng bảng TCVN3 nên nhận theo ngữ cảnh guillemet cp1252; đường dẫn Include giải GB18030; bỏ marker `<#>`; ghi UTF-8 + BOM, CRLF.

### Cắt / adapt tối thiểu (có comment trong file)

| File / nhóm | Cắt hoặc đổi | Giữ lại |
|---|---|---|
| Toàn bộ file có so sánh tên phái pinyin | Đổi `"tianwang"`→`"天王帮"`, `"wudang"`→`"武当派"` (khớp `settings/faction/门派设定.ini`, tiền lệ T2-sects) | logic so sánh/ngữ nghĩa giữ nguyên |
| `twnpc06`, `wdnpc03`, `wdnpc07` | Cắt `Include findnpctask` + khối `if allbrother_0801_CheckIsDialog(...)` đầu `main` (hook sự kiện xuân 2008, cần `GetLocalDate` chưa cài) | thoại/nhiệm vụ gốc còn lại |
| `wdnpc03` | Cắt `Include g_task/g_dialog`; thay dựng `DailogClass`/`G_TASK:OnMessage`/`GetLastDiagNpc`/`GetLocalDate`/`GetNpcName`/`NpcName2Replace` bằng `Say`/`Talk` giữ nguyên 5 tiêu đề gốc; 2 nhánh có menu dùng `Say(..., 5, "Chương 1 /ch1", ... "Chương 42 /ch5")` | toàn bộ tiêu đề, 5 lựa chọn và callbacks `ch1`–`ch5` nguyên văn |
| `wdnpc06` | Cắt `Include g_task/g_dialog/dailogsay`; `CreateNewSayEx(szTitleMsg, tbOpt)` đổi thành `Say(szTitleMsg, 2, "Nhiệm vụ kỹ năng cấp 150/dailog150skill", "Muốn thỉnh giáo việc khác/org_dailog")`; `dailog150skill` bỏ `DailogClass/G_TASK` và gọi `Talk(1,"",<lời gốc>)` | 2 lựa chọn, lời thoại và các nhánh nhiệm vụ gốc |
| `wdnpc04` | Cắt 3 `Include` newtask/xiepai/maintask và khối nhánh nhiệm vụ mới (`GetTask(1003)`, `nt_getCamp`, `task_level40_01/02/06`) nhưng giữ nhánh nhiệm vụ Võ Đang 20 bên dưới | toàn bộ thoại/nhiệm vụ 20 gốc và `add_wd(30)` |

### Hàm engine đã cài

Không thêm hàm engine nào. Các API 25 script dùng khi chạy `main` (`GetTask/SetTask`, `GetByte/SetByte`, `GetFaction/GetSeries/GetLevel`, `HaveItem/GetItemCount/DelItem/AddEventItem`, `AddNote/Msg2Player`, `GetRepute/AddRepute`, `SetRank`, `SetTimer/StopTimer/GetTimerId/GetRestTime`, `random`, `Sale`, `Talk/Say`...) đều đã có trong `lua_vm.rs`; `GetRestSec`/`GetRestCTime`/`CTime`/`FramePerSec` lấy từ `Global/TimerHead.lua` repo. Không cần `Msg2Note`/`GetLucky` hay hàm C++ mới. Không sửa C++ gốc. **Giới hạn đã biết:** `中原南区\武当派\十方殿\npc\wdnpc05\wdnpc05.lua:119-120` gọi `AddProp(1)`/`AddEng(1)` trong callback `U50_Prise2` (nhánh `Uworld50 == 50`) — hai API này chưa đăng ký trong `lua_vm.rs`; nhánh không đạt từ `main` mặc định (repo không có script nào set task 50=50) nên `main` chạy được, nếu sau này mở nhánh đó thì nói chuyện sẽ lỗi Lua (`attempt to call nil value`).

### Loại trừ tường minh trong test (`NOT_YET_PORTED`, file không có trong repo)

| Đường dẫn script | Lý do |
|---|---|
| `\script\两湖区\天王帮\寝宫\npc\twnpc10\twnpc10.lua` | Dương Anh (bang chủ Thiên Vương) — `Include` các hệ sự kiện/nhiệm vụ lớn `teachersday06_v/prize_qingyika`, `lv120skill/head`, `daiyitoushi/toushi_function`, `task/150skilltask/g_task`, `dailogsys/g_dialog`, `global/mua2/tientruyen` và dùng `DailogClass/G_TASK/GetLastDiagNpc/GetLocalDate/GetLastFactionNumber/GetTong/GetCamp/GetBit/SetBit/Msg2Faction` chưa cài; không bịa stub. World 62 vẫn thuộc phạm vi, chỉ loại trừ đúng đường dẫn script này |

### Test

- `lua_vm::tests::t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` (mở rộng T2-rest, sau đó mở rộng tiếp ở M-talker-allworlds cuối file): T2-rest bỏ world 59/61/62/81/85/86/87/91 khỏi `NOT_YET_COVERED`, thêm vào `CITIES`, `NOT_YET_PORTED` thêm `twnpc10`; sau M-talker-allworlds bỏ hẳn `NOT_YET_COVERED`/`CITIES`, thu mọi world nạp được có talker (**39 world**), khẳng định **517 distinct/510 chạy được**, **501** checked dialog/shop, 7 `NOT_YET_PORTED` + 9 `NO_DIALOG_OR_SHOP_EXCEPTIONS` tường minh theo đường dẫn (tự fail nếu mất tham chiếu/file xuất hiện lại hoặc exception bắt đầu ra dialog/shop). Quét `Sale(<id>)` bắc cầu Include trên toàn bộ 501 script checked vẫn chỉ loại trừ `Sale(97)` chết; các shop 37/38/39/57/58/59/63/64/65 đều có hàng.
- `listen::tests::t2_rest_tianwang_weapon_seller_talks_and_opens_shop_over_protocol` (mới): NPC thật world 59 `\script\两湖区\天王帮\天王帮\npc\天王帮_卖兵器的对话.lua` từ `load_npcs_from_real_maps` + `npc_by_script_in` (không tự insert), `faction="天王帮"`; talk nhận đúng `dlg_text` gốc đã port `Xem binh khí Thiên Vương bang do chúng ta tự chế tạo đây!` (script port vốn tiếng Việt, không qua khoá overlay) + option `Giao dịch`/`Không giao dịch`; `choose 1` trả `ok choose` an toàn, không fail/warp/shop, state/vị trí/tiền/túi không đổi; nói lại `choose 0` mở `shop 57`, `active_sale == Some(57)` và assert `!world.item_catalog.shop_goods(57).is_empty()`.
- `listen::tests::t2_rest_wudang_medicine_seller_talks_and_opens_shop_over_protocol` (mới): NPC thật world 81 `\script\中原南区\武当派\武当派\npc\武当派_卖药的对话.lua`, `faction="武当派"`; talk nhận đúng `dlg_text` gốc `Các lọai thuốc này đều dùng thảo dược sinh trưởng trên Võ Đang sơn chế thành, có thể cầm máu chữa thương, lại có thể tăng cường sức khỏe.` + option `Giao dịch`/`Không giao dịch`; `choose 1` trả `ok choose` an toàn, state không đổi; nói lại `choose 0` mở `shop 65`, `active_sale == Some(65)` và assert `!world.item_catalog.shop_goods(65).is_empty()`.
- Hồi quy: toàn bộ test talker/recruiter/trainer/map phái, test bao phủ 25 world, M-songjin3/M-mgr3/M-additem-args xanh nguyên văn; chỉ đổi số đếm test bao phủ 437/431 → 463/456, `NOT_YET_COVERED` 8 → 0, `NOT_YET_PORTED` 6 → 7. `cargo test -q --workspace` PASS: client 97, gameserver 286 + 16 integration, crate khác 7+2+1+14+10; 0 failed. Gate `~/harness/gates/verify.sh .` PASS (chạy ở bước riêng sau khi viết báo cáo). (Sau M-talker-allworlds: số test bao phủ 517/510, 501 checked, 9 ngoại lệ no-dialog.)

Commit local-only, chưa push.

## M-songjin4 — người chơi chết trong trận Tống Kim (`主角死亡*.lua`, `SetDeathScript`, `NpcIdx2PIdx`, hook chết trước hồi sinh)

### Kiểm kê trước khi sửa

- **Script server1 (chỉ đọc)**:
  - `server clone/server1/script/missions/宋金战场pk战/主角死亡.lua` (39 dòng, GBK comment + TCVN3 chuỗi): `--宋方玩家死亡脚本`; `OnDeath(Launcher)` dòng 3; `State = GetMissionV(1)` dòng 5, `if State ~= 2 then return` dòng 6-8; `PlayerIndex1 = NpcIdx2PIdx(Launcher)` dòng 11; `OrgPlayer = PlayerIndex` dòng 12; `DeathName = GetName()` dòng 13; nhánh killer-player dòng 15-24 (`PlayerIndex = PlayerIndex1`, `GetName`, `GetTask/SetTask(SJKILLPK)` 18-19, `GetTask/SetTask(MS_TOTALPK)` 20, `Msg2MSAll(1,str)` 22, trả `PlayerIndex = OrgPlayer` 23); tăng `MS_S_DEATHCOUNT` dòng 26-27; `SetTask(MS_TOTALKO, GetTask(MS_TOTALKO)+1)` dòng 28; `PIdx2MSDIdx(1, PlayerIndex1)` dòng 30; `GetPMParam(1, dataindex, 1)` + `SetPMParam(..., Pan+1)` dòng 31-32; `if V == MS_PKCOUNT then CheckShowKing(1)` dòng 34-35.
  - `server clone/server1/script/missions/宋金战场pk战/主角死亡1.lua` (38 dòng): `--金方玩家死亡脚本`; cùng cấu trúc nhưng dòng 4 `--Launcher为谋杀者.`; nhánh killer dòng 15-24 với chuỗi `Quân Tống`/`Quân Kim`; tăng `MS_J_DEATHCOUNT` dòng 26-27; `MS_TOTALKO` dòng 28; `if V == MS_PKCOUNT then CheckShowKing(2)` dòng 30-31; `PIdx2MSDIdx/GetPMParam/SetPMParam` dòng 34-36.
  - **Không file nào tự đăng ký death script**: grep toàn bộ server1 cho `SetDeathScript`/`主角死亡` chỉ thấy header `server clone/server1/script/missions/宋金战场pk战/宋金战场头文件.lua`:
    - dòng 80 `SetDeathScript("");` (nhánh Kim `GameOver`) và dòng 94 `SetDeathScript("");` (nhánh Tống `GameOver`) — xóa khi kết trận;
    - dòng 243 `SetDeathScript("\\script\\missions\\宋金战场pk战\\主角死亡1.lua");` trong `SJ_JoinJ`;
    - dòng 258 `SetDeathScript("\\script\\missions\\宋金战场pk战\\主角死亡.lua");` trong `SJ_JoinS`.
  - Header server1 `CheckShowKing` dòng 329-356 chỉ dùng `GetMissionV`/`SetMissionV` (đã có sẵn trong header repo `data/server/宋金战场头文件.lua:183-213`). Header server1 còn các dòng liền kề `LeaveTeam` (224,252), `SetPunish` (231,261), `SetTempRevPos` (234,265), `SetCreateTeam` (235,260), `SetPKFlag` (241,270), `ForbidChangePK` (242,271) trong `SJ_JoinS/J`/`GameOver` — **không được 2 script `主角死亡*.lua` gọi**, chỉ là hàm cùng header; lát này không cài/không khôi phục các dòng đó (giữ backlog).
  - Header repo trước lát này đã cắt hết các dòng `SetDeathScript` nên chưa có đường đăng ký. Lát này khôi phục **đúng 4 dòng** `SetDeathScript` của server1 vào `data/server/宋金战场头文件.lua` (repo hiện dòng 79/90/115/130, giữ nguyên UTF-8+BOM/CRLF và mọi dòng khác; không sửa 14 script cũ).

### Đối chiếu C++ gốc (`original-jxonline-minhphung/shared/Core/Src/`, bản `server/LINUX/...` giống)

| API / cơ chế | Bằng chứng C++ | Ngữ nghĩa đã chốt | Rust (M-songjin4) |
|---|---|---|---|
| `SetDeathScript(script)` | Đăng ký `ScriptFuns.cpp:5163`; `LuaSetPlayerDeathScript` `ScriptFuns.cpp:4311-4320`; `KPlayer.cpp:147` khởi tạo `m_dwDeathScriptId = 0`; `KPlayer.h:187`; `g_FileName2Id` `shared/Engine/Src/KFilePath.cpp:442-459` | lấy `GetPlayerIndex(L)` (global `PlayerIndex`); nếu `<=0` hoặc `Player[n].m_nIndex<=0` thì no-op; còn lại lưu `g_FileName2Id(szScript)` vào `Player[n].m_dwDeathScriptId` (per-player online, không DB). Chuỗi rỗng: C++ hash `0x12345678` nhưng `g_GetScript(id)` không có script nên vô hiệu; trạng thái quan sát tương đương xóa script. | `cb_set_death_script` + `CharacterStats.death_script: String` (mặc định rỗng; `new_wood` tạo mới, `snapshot`/`load_role` không lưu/khôi phục → mất khi logout/relog, giống `KPlayer` online). Target theo global `PlayerIndex`: chính caller ghi thẳng `ctx.player.stats.death_script`; role online khác ghi `TargetOp::DeathScript(String)` vào `apply_target_writes`; `PlayerIndex` nil/không có/không phải role online → no-op; chuỗi rỗng/blank → `String::new()` (vô hiệu). |
| `NpcIdx2PIdx(npcIndex)` | Đăng ký `ScriptFuns.cpp:5153`; `LuaNpcIndexToPlayerIndex` `ScriptFuns.cpp:4322-4344`; `MAX_NPC=16384` server `KNpc.h:20` | lấy arg1 → `int`; nếu `<=0` hoặc `>=MAX_NPC` → 0; nếu `Npc[idx].m_Index>0 && Npc[idx].IsPlayer()` và `GetPlayerIdx()>0` → trả `PlayerIndex` đó; còn lại 0 (kể cả NPC thường). | `cb_npc_idx_to_pidx` + `MissionState.npc_player_index`/`set_player_npc_owner`: kiểm `1..16383`; map `npc_index -> player_index` (mirror `Npc[].m_nPlayerIdx`), trả `player_index` nếu role còn online (`directory.get`), ngược lại 0. Production hiện chưa có NPC mang player (engine không có đường PvP damage), map rỗng → mọi NPC killer trả 0 đúng C++; test/e2e đăng ký `set_player_npc_owner` để kiểm nhánh killer-player. |
| Hook chết `Player.OnDeath(m_nLastDamageIdx)` | `KNpc.cpp:943` `KNpc::DoDeath` (player phải đang fight mode `KNpc.cpp:955`); `KNpc.cpp:2338` `m_nLastDamageIdx = nAttacker`; `KNpc.cpp:1026-1099` `KNpc::OnDeath`: trong `if (WaitForFrame())` tại `:1052-1056` nếu `IsPlayer()` và `Player[m_nPlayerIdx].m_dwDeathScriptId != 0` thì `sprintf(szNpcIndex,"%d",m_nLastDamageIdx); Player[m_nPlayerIdx].ExecuteScript(id,"OnDeath",szNpcIndex);` sau đó mới `DoRevive()` tại `:1082`; `KPlayer::ExecuteScript` `KPlayer.cpp:4600-4650` đặt global `PlayerIndex = m_nPlayerIndex` (người chết) và truyền `nParam` = szNpcIndex làm arg `OnDeath` | Script death chạy **trước** `DoRevive`/hồi sinh: `PlayerIndex` khởi đầu là người chết (nên `GetName()` = tên người chết, `GetTask/SetTask(MS_TOTALKO)` tác động người chết), `Launcher` = NPC index của kẻ gây sát thương cuối; script tự đổi `PlayerIndex = NpcIdx2PIdx(Launcher)` để thao tác killer (nếu killer là player) rồi trả về người chết. Không có death script thì chết/hồi sinh bình thường. | `Role`/`CharacterStats.death_script`; `combat::hit_role`/`tick_role_poison` không revive ngay mà trả death; `combat::tick_npcs_with_deaths` gom `PlayerDeath { account, character_id, killer_npc_id }`, role vẫn `life=0` tại vị trí/world lúc chết; `listen::tick_world_npcs_with_deaths` → `settle_player_deaths` (giữ lock accounts xuyên suốt, M-songjin4-fix) gọi `run_role_script_locked(..., "OnDeath", Some(killer_npc_id))` với `PlayerIndex` = người chết rồi áp snapshot stats/task/message và mới gọi `combat::revive_role`; sau đó `settle_poison_kills` và vòng save `save_pending`. `tick_npcs` cũ giữ wrapper hồi sinh ngay (cho test gọi trực tiếp); không có death script thì `resolve_role_death` gọi `revive_role` ngay trong tick như trước. |
| `GetTask(id)` / `SetTask(id, value)` theo `PlayerIndex` | Đăng ký `ScriptFuns.cpp:4997-4998`; `LuaGetTaskValue` `:975-989`; `LuaSetTaskValue` `:990-1002`, cả hai đọc `GetPlayerIndex(L)` | đọc/ghi task của role được global `PlayerIndex` chọn, không phải luôn caller. | `cb_get_task`/`cb_set_task` sửa thành target-aware: caller đọc/ghi `ctx.player.stats.tasks`; `PlayerIndex` là role khác đọc `TargetView.tasks` (snapshot `refresh_target_views`) và ghi `TargetOp::Task(id,value)` (đồng thời cập nhật `target_views` để đọc lại trong cùng script), `listen::apply_target_writes` áp vào role đích + persist. Cần cho nhánh killer (`SJKILLPK`/`MS_TOTALPK`) và người chết (`MS_TOTALKO`). |

**Các API trong 2 script đã có sẵn, dùng lại (không sửa ngữ nghĩa ngoài `GetTask/SetTask` target-aware)**: `GetMissionV`/`SetMissionV` (M5.2), `GetName` (tra theo global `PlayerIndex`, M-mgr), `Msg2MSAll` (snapshot recipients, M-mgr/M-songjin2), `PIdx2MSDIdx` (M-mgr), `GetPMParam`/`SetPMParam` (M-songjin3, kể cả slot `dataIndex=0` khi `PlayerIndex1=0`), `CheckShowKing` (Lua header repo), `Include("宋金战场头文件.lua")`, hằng `MS_*`/`SJ*`.

**API không cần vì 2 script không tới/không gọi (backlog, không cài tự chế)**: `SetPKFlag`, `ForbidChangePK`, `LeaveTeam`, `SetPunish`, `SetTempRevPos`, `SetCreateTeam` (header server1 `SJ_JoinS/J`/`GameOver`, không có trong 2 script chết); `AddRepute`/`Earn`/`AddItem`/`GetSex`/`GetRepute` (WinBonus, không gọi ở đây); `GetLeadLevel`/`CheckGoFight`/`ShowTheKing`/`HideNpc`/`GiveBackBonus`/`WriteLog` (script/header khác); `NewWorld`/`SetRevPos`/`SetLogoutRV`/`SetCurCamp`/`SetTaskTemp`/`SetFightState` (2 script chết không gọi — chúng chỉ đọc/ghi task, mission value, PM param, message). Các API này vẫn giữ trạng thái backlog như M-songjin3.

### Script đã port / header / thay đổi engine

- **Port mới 2 script** từ server1 bằng chuyển mã theo đoạn lexical: comment GBK (chữ Hán `--宋方玩家死亡脚本`, `--金方玩家死亡脚本`, `--Launcher为谋杀者.`) giữ Unicode; chuỗi trong `"..."` giải TCVN3→UTF-8 đúng `TCVN3_TABLE` (`Quân Kim`, `Quân Tống`, `Đánh trọng thương`, `tổng PK là`), không còn byte ngoài bảng; `Include("\\script\\missions\\宋金战场PK战\\宋金战场头文件.lua")` → `Include("宋金战场头文件.lua")`; ghi UTF-8+BOM, CRLF:
  - `data/server/script/missions/宋金战场pk战/主角死亡.lua`
  - `data/server/script/missions/宋金战场pk战/主角死亡1.lua`
  - **Không có cut `[M-songjin4 cut]`** trong 2 file vì sau khi cài API mọi lời gọi đều tồn tại; không bịa/sửa logic, giữ nguyên thứ tự dòng và `CheckShowKing(1/2)`.
- **Sửa tối thiểu header repo** `data/server/宋金战场头文件.lua` (UTF-8+BOM/CRLF giữ nguyên): khôi phục đúng 4 dòng `SetDeathScript` từ server1 (2 dòng `SetDeathScript("")` sau `SetLogoutRV(0)` trong 2 nhánh `GameOver`; 1 dòng trong `SJ_JoinJ` trỏ `主角死亡1.lua`; 1 dòng trong `SJ_JoinS` trỏ `主角死亡.lua`). Lý do bắt buộc: 2 script server1 không tự đăng ký, chỉ header gọi `SetDeathScript` lúc vào trận và xóa lúc kết trận; không khôi phục thì không có đường đăng ký thật. Không sửa dòng nào khác của header/14 script Tống Kim.
- `bins/gameserver/src/player.rs`: `CharacterStats.death_script: String` (mặc định rỗng ở `new_wood`; không thêm cột DB/không vào `PersistedCharacter`).
- `bins/gameserver/src/lua_vm.rs`: `MAX_NPC=16384`; `MissionState.player_npc_owners` + `set_player_npc_owner`/`npc_player_index`; `cb_set_death_script`; `cb_npc_idx_to_pidx`; đăng ký 2 tên; `cb_get_task`/`cb_set_task` target-aware + `TargetOp::Task(i32,i32)`; `TargetOp::DeathScript(String)`.
- `bins/gameserver/src/combat.rs`: `revive_role` `pub(crate)`; `hit_role`/`tick_role_poison` chỉ báo death (không tự revive khi có death script); `PlayerDeath`; `tick_npcs_with_deaths` trả `(Vec<PoisonKill>, Vec<PlayerDeath>)` và giữ role chết nguyên trạng đến khi `settle_player_deaths`; `tick_npcs` wrapper tương thích test cũ (revive ngay nếu có death deferred).
- `bins/gameserver/src/listen.rs`: `tick_world_npcs_with_deaths`; `settle_player_deaths` (chạy `OnDeath` trước `revive_role`, áp snapshot stats/messages/skills/bag, role không có script tiếp tục revive ngay), `run_role_script_locked` (cùng ngữ nghĩa `run_role_script` nhưng nhận `&mut accounts` caller đang giữ lock); `serve` giữ lock `accounts` từ `tick_world_npcs_with_deaths` qua `settle_player_deaths` → `settle_poison_kills` → vòng save pending rồi mới nhả; `apply_target_writes` xử lý `TargetOp::Task`/`DeathScript`. (Lịch sử trước M-songjin4-fix từng nhả lock trước `settle_player_deaths`/`settle_poison_kills`; xem mục M-songjin4-fix cuối file.)
- Không nạp map mới, không sửa settings/Region_S/client/schema DB; không đổi M-mgr3/OpenMission/pending_warp/potion/AddItem/scheduler ngoài điểm nối hook chết.

### Thứ tự thời điểm / đối tượng đã chốt

- Khi NPC đánh (melee/cast) hoặc độc tick làm `role.stats.life <= 0`: nếu `death_script` rỗng → `revive_role` ngay trong tick như mọi trước đây (regression death thường world 53/world 44 không đăng ký script giữ nguyên); nếu có script → role **chưa hồi sinh**, vẫn `life=0`, vẫn ở `(world,x,y)` lúc chết, `killer_npc_id` = `NpcInstance.id` gây sát thương cuối (poison dùng `npc_id` trong `PlayerPoison`), gom `PlayerDeath`.
- `settle_player_deaths` chạy `OnDeath(Launcher=killer_npc_id)` với `PlayerIndex` = người chết (đăng ký directory), **trước** `revive_role`; script thấy `GetMissionV(1)==2` (nếu khác return ngay nhưng vẫn revive sau đó), tăng task/giá trị mission/PM param, gửi `Msg2MSAll`; nếu killer là player-owned NPC mapping dương thì đổi `PlayerIndex` sang killer để cập nhật task killer qua `TargetOp::Task`, sau đó trả về người chết; sau script mới `revive_role` (dùng `rev_pos` hiện tại, đặt `pending_warp`/`save_pending`, message hồi thành). Khác C++ duy nhất phần animation `WaitForFrame` (engine Rust không mô hình khung chết): script chạy ở cùng tick giải quyết chết thay vì sau vài frame chết, nhưng thứ tự trước revive và trạng thái quan sát (life 0/vị trí chết) khớp C++.
- Khi `GameOver` (timer4 GO_TIME hủy sớm hoặc timer5 hết giờ hoặc đại tướng chết) chạy: 2 dòng `SetDeathScript("")` server1 xóa script cho từng mission player (caller trực tiếp, người khác qua `TargetOp::DeathScript("")`), role ngoài mission không bị đụng.

### Test chứng minh

- (a) API mới:
  - `lua_vm::tests::set_death_script_stores_on_player_index_clears_on_empty_and_skips_unknown_targets`: caller set/clear/blank/missing arg; `PlayerIndex=2` ghi `TargetOp::DeathScript(r"\script\other.lua")` cho acc-b/char22 mà không đổi caller; `PlayerIndex=99`/nil no-op.
  - `lua_vm::tests::npc_idx_to_pidx_reads_engine_player_npc_owners_and_checks_bounds`: `-1/0/1/16383/16384/99999/nil` → 0; đăng ký slot 7→player 2 → trả 2; slot 8 →0; đăng ký biên sai (0/16384/owner -1) bỏ; release player 2 → slot 7 trả 0.
  - `lua_vm::tests::get_task_and_set_task_follow_player_index_and_emit_target_task_writes`: `PlayerIndex=2` GetTask đọc `TargetView.tasks` (5,0), SetTask ghi `TargetOp::Task(11,7)`/`Task(12,9)` + đọc lại ngay thấy 9; trả `PlayerIndex=1` đọc/ghi task caller (1,2 → task10=7, task11 vẫn 2).
- (b) Script thật unit:
  - `lua_vm::tests::real_songjin_player_death_scripts_count_both_camps_and_killer_branch`: chạy thật 2 script + header repo; Song script với launcher player-backed slot 700→player2 (killer JinKiller): mission V4 49→50, `CheckShowKing(1)` set V11=1; người chết task251 0→1; killer task234 1→2, task250 2→3 qua `TargetWrite`; `PIdx2MSDIdx(1,2)=2` → PM param dataIndex2 param1 0→1 (slot0 vẫn 0); `Msg2MSAll` đúng chuỗi TCVN3 `<#>Quân Kim JinKiller<#>Đánh trọng thương quân Tống SongDead<#>, tổng PK là 2` tới cả 2 recipient; State=1 return sớm không đổi gì. Jin script với launcher 999 (không phải player) → nhánh killer bỏ qua, V3 49→50, `CheckShowKing(2)` V12=1, task251 0→1, task234 không đổi, PM param dataIndex0 param1=1, không message.
- (b) Trận thật world 44 + header thật + đánh chết thật:
  - `listen::tests::songjin_player_death_scripts_run_before_revive_for_both_camps_and_outsider_unchanged`: world 44 thật, `InitMission`/`SJ_JoinS`/`SJ_JoinJ`/`RunMission` thật; 2 role vào mission được header đăng ký đúng `主角死亡.lua`/`主角死亡1.lua`; NPC giết thật lần lượt cả 2 (loop frame tới khi chết), trước `settle_player_deaths` role `life=0` và vẫn ở `(44,31168,133472)`; sau settle mission V4=1, V3=1, state1=2, V11/V12=0, timer4 còn; mỗi người chết task251=1, task234 không có, `pending_warp` `(44,28352,143968)`/`(44,50720,102880)`, rev `(44,49)/(44,50)`, life max, fight_state 0, poison none, script vẫn giữ, nhận `msg Bạn bị trọng thương...`, không có message PK; PM param dataIndex0 param1=2 (cả 2 killer NPC → không có player killer); outsider world 44 không mission/không script chết ngay trong tick (`life=max`, warp `(44,50720,102880)`, task251 None, không đụng mission); giao thức `npcs` phát đúng `warp 44 …` + msg. Sau đó map killer NPC 201→`PlayerIndex` của Jin (`set_player_npc_owner`) để chạy nhánh killer-player thật qua hook: Song chết lần 2 → V4=2, V3=1, slot0 param1 giữ 2, Jin dataIndex2 param1=1, Jin task234=1/task250=1, Song task251=2, message `<#>Quân Kim SJJin<#>Đánh trọng thương quân Tống SJSong<#>, tổng PK là 1` tới cả 2.
  - (c) `listen::tests::songjin_timer4_early_cancel_game_over_clears_death_scripts_for_mission_players_only`: timer4 thật chạy 91 callback (`GO_TIME=90`) với 1+1 player ≤10 → `ReportMemberState` `AddGlobalCountNews` + `CloseMission(1)` → `EndMission`/`GameOver`; mission 44/1 đóng đúng ở step91; 2 role trong mission được header đăng ký script trước đó đều bị `SetDeathScript("")` xóa sạch; role ngoài mission có `death_script` đặt tay vẫn giữ nguyên. Đồng thời e2e scheduler `songjin_system_time_task_opens_at_20_00_and_battle_timer_closes_with_game_over_warp` thêm assert: sau signup `sksa/skjb` có script đúng phe, sau timer5 `GameOver` cả hai đều rỗng (mọi kỳ vọng cũ giữ nguyên).
- (d) Hồi quy / thay đổi kỳ vọng có lý do:
  - `lua_vm::tests::real_close_mission_game_over_applies_header_reset_to_each_player_once`: thêm `TargetOp::DeathScript(String::new())` vào expected cho nhánh Jin (vì header repo giờ gọi `SetDeathScript("")` sau `TaskTemp` đúng server1 dòng 80) và đặt `a.stats.death_script` trước khi chạy để assert `GameOver` xóa trên caller nhánh Tống (server1 dòng 94); các op khác giữ nguyên thứ tự.
  - `listen::tests::songjin_system_time_task_opens_at_20_00_and_battle_timer_closes_with_game_over_warp` chỉ thêm assertion death_script như trên, không nới/đổi assertion nào.
  - Toàn bộ test còn lại (boot/region/signup/WinBonus/AddItem/revive 2×2/scheduler 20:00, M-mgr/M-mgr3, potion/tick, talker all-worlds xanh, M-songjin/M-songjin2/M-songjin3) xanh nguyên văn. `cargo test -q --workspace` PASS: client 97, gameserver 292 (286 cũ + 6 test mới), protocol_persistence 16, crate khác 7+2+1+14+10; 0 failed. Gate `~/harness/gates/verify.sh .` chạy ở bước riêng sau khi viết báo cáo: PASS.
  - Fail-before: trước lát này header repo không đăng ký death script và `NpcIdx2PIdx`/`SetDeathScript` chưa đăng ký trong `lua_vm.rs`; script `主角死亡*.lua` chưa có trong repo (Lua error/không chạy), chết trong trận chỉ hồi sinh thường, không tăng mission V3/V4/task251/PM param, không có message/không xóa script khi GameOver.
- (e) Hồi quy chết thường ngoài mission/không script: `combat::tests` và `listen::tests::monster_poison_death_revives_player_like_a_hit_death_over_protocol` / `songjin_world44_death_and_town_portal_use_ported_revive_points` / `poison_resolves_before_potion_chunk_on_coinciding_tick` vẫn xanh; trong test mới role outsider chết ngay khi tick, không chạy `OnDeath`, task/mission không đổi.

### Backlog còn lại

- Các hàm cùng header server1 chưa cài/khôi phục (không được 2 script chết gọi): `SetTempRevPos`, `SetPunish`, `SetPKFlag`, `ForbidChangePK`, `LeaveTeam`, `SetCreateTeam`; `ShowTheKing`/`SHOWKINGTIME1/2` + `HideNpc`, `GiveBackBonus`, `WriteLog` vẫn backlog như M-songjin3.
- Engine Rust chưa có đường PvP player-vs-player damage nên `NpcIdx2PIdx` production chỉ trả 0 cho NPC killer; API đã sẵn map `set_player_npc_owner` và test phủ nhánh killer-player, nhưng chưa có hệ thống combat PvP thật tạo `Npc[player].IsPlayer()`.
- Không mô phỏng animation chết `WaitForFrame` của C++ (script chạy cùng tick lúc life về 0, trước revive); không persist `death_script` DB (giống `KPlayer::m_dwDeathScriptId` chỉ trong RAM, logout/relog mặc định rỗng; `GameOver` xóa khi kết trận).
- `SetDeathScript` chuỗi rỗng/blank: C++ `g_FileName2Id("")` khác 0 nhưng `g_GetScript` không khớp nên vô hiệu; Rust chuẩn hóa thành rỗng/vô hiệu (đã ghi trong bảng).
- Client đồ hoạ chưa chạy kiểm lại Tống Kim/death script (như các lát trước); chưa thêm test Sqlite relog riêng cho death script (mất script khi relog là hành vi gốc, đã có test relog các field khác).


## M-songjin4-fix — giữ lock `accounts` xuyên suốt settle death script (sửa race M-songjin4)

### Lỗi race trước khi sửa

- `bins/gameserver/src/listen.rs` (bản `3da1fb170`): `serve` gọi `tick_world_npcs_with_deaths(&world, &mut accounts, now)` rồi **`drop(accounts)` trước `settle_player_deaths(&world, player_deaths, now)`** (`listen.rs:439-442` cũ). `settle_player_deaths` chỉ lock `accounts` để đọc `death_script`, nhả lock, gọi `run_role_script` (bên trong `run_role_script:1222-1264` cũ lock `accounts` đọc snapshot rồi nhả lock khi chạy Lua, rồi lock lại áp `apply_target_writes`/deliver), sau đó lock lại để `role.stats = snap.stats` (`:647` cũ), `pending_msgs.extend`, `revive_role`.
- Trong cửa sổ không lock đó, client thread gọi `command` (`listen.rs:1078-1084`) có thể chạy các lệnh lock `accounts` riêng (`move`, `use`, `equip`, `talk`, `logout`/`close_session` `listen.rs:988-1002`). Hệ quả: lệnh `use`/`equip`/`talk` đã `commit_change`/persist rồi bị `role.stats = snap.stats` (snapshot cũ lấy trước Lua) ghi đè → mất item/ghi đè bag/task (lost update); `logout`/disconnect đúng cửa sổ persist nhân vật `life=0` rồi xóa `role`, `settle_player_deaths` thấy `None` → `continue`, không `revive_role`, không chạy xong `OnDeath` → nhân vật vào lại vẫn chết chưa hồi sinh.
- Lỗi không do test cũ bắt vì test cũ gọi `settle_player_deaths` tuần tự một thread, không có client thread chen giữa lúc `OnDeath` chạy.

### Cách sửa (giữ lock xuyên suốt)

- `bins/gameserver/src/listen.rs:439-452` (`serve`): bỏ `drop(accounts)` trước two settle. Thứ tự tick giữ nguyên `tick_system_time_tasks` → `tick_role_timers` → `tick_mission_timers` → `tick_world_npcs_with_deaths` → **`settle_player_deaths(&world, &mut accounts, player_deaths, now)`** (`:440`) → **`settle_poison_kills(&world, &mut accounts, poison_kills, now)`** (`:441`) → vòng save `save_pending` trên cùng guard `accounts` → `drop(accounts)` (`:452`) rồi mới dọn `ground_items`/log. Khan hiệu lực lock liền mạch từ lúc gom `PlayerDeath`/`PoisonKill` đến khi chạy xong `OnDeath`, áp snapshot/outcome và `revive_role` xong mới nhả.
- `bins/gameserver/src/listen.rs:597` (`settle_player_deaths`): nhận `accounts: &mut HashMap<String, Account>` (caller đang giữ lock), bỏ mọi lần `world.accounts.lock()` bên trong. Đọc `death_script` từ `accounts`, gọi `run_role_script_locked` (`:1283`), rồi lấy `role` từ cùng `accounts` để áp `role.stats = snap.stats`, `pending_msgs.extend(outcome.messages)`, skill/bag pending_events, `stat_dirty/save_pending`, và `revive_role` nếu `life <= 0` — đúng ngữ nghĩa cũ, chỉ khác lock không nhả.
- `bins/gameserver/src/listen.rs:1283` (`run_role_script_locked`): bản locked của `run_role_script` (`:1222`, giữ nguyên cho client command): nhận `world, accounts: &mut HashMap<...>, acct_name, script, func, sel`; bind mission + `refresh_target_views` dưới `missions` lock đang khi caller giữ `accounts`; dựng `ScriptPlayerView` từ `role` hiện có; gọi `run_view_script` (tự lock `root` rồi `missions`, chạy Lua, `apply_world_effects`) khi vẫn giữ `accounts`; áp `apply_target_writes(world, accounts)` (kể cả khi Lua trả Err, giống `run_role_script`); nếu Ok thì áp `apply_logout_rv_writes`, `deliver_mission_messages`, `deliver_global_news` trực tiếp trên `accounts`, trả `(ScriptOutcome, RoleSnapshot)`. Không tạo cơ chế lock mới: tái dùng đúng pattern caller-giữ-lock mà `tick_role_timers` (`:1553+`) và `tick_mission_timers` (`:1644+`) đã dùng khi gọi `run_view_script`/`run_script_with_env` dưới lock `accounts`.
- Thứ tự lock: giữ nguyên bất biến hiện hữu `accounts` → `root` → `missions` (và `accounts` → `npcs`/`ground_items` khi tick/spawn drops; `accounts` → `missions` trong bind/apply_target_writes chỉ lấy `missions`, không lock ngược `accounts`). `run_role_script_locked` không lock lại `accounts`, nên không deadlock; các chỗ khác lock `missions`/`root` rồi không giữ khi lock `accounts`.

### `settle_poison_kills` — cùng hazard, sửa nhất quán

- Cũ (`listen.rs:734+` bản `3da1fb170`, gọi sau `drop(accounts)`): lock `accounts` lấy `prev_temps`, nhả lock, gọi `run_role_script` (nhả lock trong lúc chạy script OnDeath của NPC bị độc giết), `spawn_kill_drops` (lock `ground_items`), rồi lock lại `accounts` áp `role.stats = snap.stats`, `push_training_progress`, `add_combat_exp`, `persist`, pending events/messages. Vì role độc thủ (poisoner) vẫn sống nên không có lỗi "chết chưa hồi sinh", nhưng cùng hazard lost-update: client command chen vào giữa lúc script chạy rồi bị `role.stats = snap.stats` cũ ghi đè (và `drop_notice`/exp cộng dồn có thể lệch). Do đó sửa nhất quán: `settle_poison_kills` (`listen.rs:733`) nhận `accounts: &mut HashMap<...>`, dùng `run_role_script_locked` (`:1283`) cho `OnDeath` của NPC, giữ đúng hành vi cũ (kể cả `drop_notice` vẫn spawn khi role không còn/`prev_temps` None), gọi dưới cùng guard `accounts` trong `serve`; test helper `combat2_tick` (`listen.rs:4750-4754`) cũng giữ guard `accounts` qua `tick_world_npcs` + `settle_poison_kills`.

### Test race và mức chứng minh

- Test mới `listen::tests::death_script_settle_holds_accounts_lock_until_revive_completes` (`bins/gameserver/src/listen.rs` cuối file):
  - Dựng world test với root tạm chứa script fixture `\script\racedeath.lua`; `OnDeath` ghi file `entered` (gate) rồi busy-wait tới khi test ghi file `release` (có deadline `os.time()+10` chống treo), sau đó `SetTask(251, 1)`; role `race` có `death_script` trỏ fixture, `life=0`; thread settle tự lock `accounts` gọi `settle_player_deaths(&world, &mut accounts, vec![death], 1000)` (đúng đoạn `serve` đã sửa).
  - Main thread chờ file gate xuất hiện (chứng tỏ `OnDeath` đang chạy giữa settle), rồi trong 50ms liên tục `world.accounts.try_lock()`; nếu lấy được lock trong lúc `OnDeath` chưa xong thì ghi nhận `acquired_during_script = true` và cố chèn task 999 (mô phỏng client command chen vào). Sau đó ghi `release`, join settle, xóa temp dir.
  - Assert sau sửa: `!acquired_during_script` (lock bị giữ suốt lúc OnDeath), `life == life_max` (đã revive), `task251 == Some(1)` (OnDeath chạy xong và được áp), `task999 == None` (không client mutation nào chen được giữa settle; nếu chen trước sửa còn bị snapshot cũ ghi đè).
  - Mức chứng minh: test khoá hành vi thật ở mức lock/thread (không chỉ test cấu trúc), dùng file gate/release để đồng bộ, không sleep dài (chỉ vòng poll 1ms tối đa 50ms; chạy ~0.17s).
  - **Fail-before đã chạy thực tế**: trên worktree tạm ở `HEAD` `3da1fb170` (code cũ chưa sửa) với cùng fixture, test tương đương gọi `settle_player_deaths(&world, vec![death], 1000)` cũ → `world.accounts.try_lock()` lấy được lock ngay trong lúc `OnDeath` đang chờ release → panic `accounts lock must stay held while OnDeath runs`; tức test fail trước sửa, pass sau sửa.

### Hồi quy / giới hạn phạm vi

- Chỉ sửa `bins/gameserver/src/listen.rs` (code `serve`, `settle_player_deaths`, `settle_poison_kills`, thêm `run_role_script_locked`, cập nhật call sites test `combat2_tick` và 2 test M-songjin4 sang signature `&mut accounts`), test mới, và `BAO_CAO.md`; không sửa `combat.rs`/script/header/settings/Region/client/schema DB, không đổi hành vi mission timer/role timer/pending_warp/potion/AddItem/scheduler/GameOver.
- Các test đã chạy xanh sau sửa: `listen::tests::songjin_player_death_scripts_run_before_revive_for_both_camps_and_outsider_unchanged`, `listen::tests::songjin_timer4_early_cancel_game_over_clears_death_scripts_for_mission_players_only`, `listen::tests::death_script_settle_holds_accounts_lock_until_revive_completes`, `listen::tests::songjin_system_time_task_opens_at_20_00_and_battle_timer_closes_with_game_over_warp`, `lua_vm::tests::real_close_mission_game_over_applies_header_reset_to_each_player_once`, `listen::tests::poison_kill_rewards_the_last_poisoner_like_a_direct_kill_over_protocol`, `listen::tests::monster_poison_death_revives_player_like_a_hit_death_over_protocol`, `listen::tests::songjin_world44_death_and_town_portal_use_ported_revive_points` (8 passed); hồi quy toàn workspace `cargo test -q --workspace` PASS (client 97, gameserver 293 = 292 cũ + 1 test race mới, protocol_persistence 16, crate khác 7+2+1+14+10; 0 failed); gate `~/harness/gates/verify.sh .` PASS.

## M-talker-allworlds — mở assertion dialog/shop cho talker của mọi world nạp được

### Kiểm kê trước sửa (HEAD `878ca1a7f`, trước mọi thay đổi)

- Quét đúng theo code test + engine: `world::load_worlds` → `region::load_map` cho từng slot → `combat::build_npcs` → NPC `kind == 3` và `script` khác rỗng, dedup theo đường dẫn chữ thường, rồi chạy `run_script("main", pv)` với `grant_view(&tables, 0, 0)` đặt `pv.world = map.id`.
- Kết quả thật: **57 world nạp được**, **39 world có talker** (25 world `CITIES` + **14 world ngoài `CITIES`**), **517 distinct script / 640 instance**. Trong đó 463 distinct thuộc 25 world `CITIES` (456 chạy được sau 7 `NOT_YET_PORTED`), còn **54 distinct / 118 instance chỉ thuộc 14 world ngoài `CITIES`**; không có script dùng chung giữa hai nhóm.
- Đính chính số cũ trong báo cáo T2-rest: con số “36 world có talker / 511 distinct / 504 chạy được / 12 world ngoài CITIES / 48 script” thiếu chính xác. Quét lại cho thấy 6 script không có `function main` (4 script chết NPC ở world 44, 2 script quái `OnDeath` ở world 69/79) bị bỏ khỏi kiểm kê cũ; 54 − 6 = 48 script, và 2 world 69/79 chỉ có đúng 1 script không `main` nên bị loại khỏi đếm world. Thực tế code test cũ vẫn thu đủ **517 distinct** và chạy `main` cho **510 script** sau 7 `NOT_YET_PORTED`, nhưng chỉ assert dialog/shop trên 463/456 script của `CITIES`.
- Chạy thử `main()` cho toàn bộ 54 script ngoài `CITIES` trước sửa: **54/54 file tồn tại và `main` trả `Ok`** (không lỗi file thiếu, Include thiếu, hàm Lua thiếu hay lỗi logic); **45** script ra dialog hoặc shop; **9** script không ra dialog/shop. Không có script nào cần port/sửa file ở lát này.
- 9 script không ra dialog/shop đều có căn cứ trực tiếp từ server1 (chỉ đọc): 6 script server1 chỉ định nghĩa `OnDeath`, không có `main`; 2 script server1 có `main(sel)` rỗng 69 byte; 1 script (`衡山派_独孤剑对话.lua`) repo là stub rỗng còn server1 là world quest 8,5 KB dùng hệ chưa cài.

| World | Thư mục map | Distinct (instance) ngoài CITIES | `main` Ok trước | Lỗi file/Include/API trước | Dialog/shop đạt | Ngoại lệ no-dialog |
|---:|---|---:|---:|---:|---:|---:|
| 16 | `西南北区\峨嵋派\前殿` | 1 (1) | 1 | 0 | 1 (`emnpc07`) | 0 |
| 44 | `中原北区\宋金战场` | 10 (74) | 10 | 0 | 6 (2 quân y + 2 quân y hậu phương + 2 chủ quản Tống/Kim) | 4 (4 script chết NPC) |
| 53 | `两湖区\巴陵县` | 30 (30) | 30 | 0 | 30 | 0 |
| 56 | `两湖区\衡山派\衡山派` | 2 (2) | 2 | 0 | 2 | 0 |
| 57 | `两湖区\衡山派\衡山大厅` | 2 (2) | 2 | 0 | 0 | 2 (`张琳心`, `独孤剑`) |
| 58 | `两湖区\衡山派\独孤剑卧室` | 1 (1) | 1 | 0 | 0 | 1 (`独孤雯`) |
| 60 | `两湖区\天王帮\前殿` | 1 (1) | 1 | 0 | 1 (`twnpc02`) | 0 |
| 68 | `两湖区\天王帮\青螺岛` | 1 (1) | 1 | 0 | 1 (`twnpc11`) | 0 |
| 69 | `两湖区\天王帮\青螺岛山洞` | 1 (1) | 1 | 0 | 0 | 1 (`twenemy06_2`) |
| 79 | `中原南区\襄阳\襄阳城衙门秘道` | 1 (1) | 1 | 0 | 0 | 1 (`wdenemy06`) |
| 84 | `中原南区\武当派\紫霄大殿` | 1 (1) | 1 | 0 | 1 (`wdnpc02`) | 0 |
| 109 | `中原北区\少林派\方丈禅室` | 1 (1) | 1 | 0 | 1 (`路人_方丈玄因`) | 0 |
| 161 | `西南南区\翠烟门\主房` | 1 (1) | 1 | 0 | 1 (`路人_尹含烟`) | 0 |
| 186 | `江南区\五毒教\墨蛛寨` | 1 (1) | 1 | 0 | 1 (`路人_桑珠`) | 0 |
| **Hợp 14 world ngoài CITIES** | | **54 (118)** | **54** | **0** | **45** | **9** |

Trước/sau lát không đổi file script nào: 54 script ngoài CITIES vẫn 54/54 chạy `main` Ok; assertion dialog/shop mở rộng từ 456 script (world `CITIES`) lên **501 script** (510 chạy được trừ 9 ngoại lệ no-dialog), tức +45 script ngoài `CITIES` được kiểm nội dung dialog/shop.

### Danh sách script không ra dialog/shop và cách xử lý (ngoại lệ tường minh theo đường dẫn)

Tất cả 9 script được đưa vào hằng `NO_DIALOG_OR_SHOP_EXCEPTIONS` của test (unittest tự fail nếu script không còn NPC tham chiếu, file mất, hoặc sau này `main` bắt đầu ra dialog/shop). Không tạo thoại giả, không sửa script gốc, không port script server1 cho 9 trường hợp này.

| Đường dẫn script | NPC instance (`kind=3`) | Bằng chứng server1 | Phán quyết |
|---|---|---|---|
| `\script\missions\宋金战场pk战\宋兵死亡.lua` | world 44, 33 instance trải nhiều template (60, 62, 58, 54, 55) | Server1 chỉ có `function OnDeath(Launcher)` + `GetMissionV/SetTask/Msg2Player/CheckShowKing`, không có `function main` | Script xử lý chết NPC, không phải talker; ngoại lệ |
| `\script\missions\宋金战场pk战\金兵死亡.lua` | world 44, 33 instance trải nhiều template (63, 61, 59, 56, 57) | Server1 chỉ có `function OnDeath(Launcher)`, không có `function main` | Như trên; ngoại lệ |
| `\script\missions\宋金战场pk战\宋方大将死亡.lua` | world 44, template 48 `南宋将军` ×1 | Server1 chỉ có `function OnDeath()`, không có `function main` | Như trên; ngoại lệ |
| `\script\missions\宋金战场pk战\金方大将死亡.lua` | world 44, template 50 `金国大将` ×1 | Server1 chỉ có `function OnDeath()`, không có `function main` | Như trên; ngoại lệ |
| `\script\两湖区\衡山派\衡山大厅\npc\衡山派_张琳心对话.lua` | world 57, template 139 `张琳心` ×1 | Server1 69 byte: `function main(sel) end;` (comment `世界任务`) | Bản gốc rỗng, không thoại; ngoại lệ |
| `\script\两湖区\衡山派\独孤剑卧室\npc\衡山派_独孤雯对话.lua` | world 58, template 410 `独孤雯` ×1 | Server1 69 byte: `function main(sel) end;` | Bản gốc rỗng, không thoại; ngoại lệ |
| `\script\两湖区\衡山派\衡山大厅\npc\衡山派_独孤剑对话.lua` | world 57, template 138 `独孤剑` ×1 | Repo là stub `main(sel) end;` 69 byte; server1 8.538 byte là world quest `武林向背` (`DailogClass/G_ACTIVITY/GetLastDiagNpc/GetNpcName/NpcName2Replace`, `Include` `global/chuangong`, `task/lv120skill/head`, `activitysys/npcdailog`, `lib/awardtemplet`, `dailogsys/g_dialog`) | Hệ world quest/activity chưa cài; ngoại lệ + backlog |
| `\script\两湖区\天王帮\青螺岛山洞\npc\twenemy06_2\twenemy06_2.lua` | world 69, template 57 `屠人` ×1 | Server1 chỉ có `function OnDeath()` (trao item 96 theo task 3), không có `function main`; repo còn Include cũ thiếu nhưng `main` không tồn tại ở cả hai bản | Script chết quái; ngoại lệ |
| `\script\中原南区\襄阳\襄阳城衙门秘道\npc\wdenemy06\wdenemy06.lua` | world 79, template 53 `襄阳守将` ×1 | Server1 chỉ có `function OnDeath()` (thoại nằm trong `OnDeath`), không có `function main` | Script chết quái; ngoại lệ |

Ghi chú: không có API engine nào thiếu dùng chung hay gọi từ nhánh `main` của 54 script ngoài `CITIES`; không cần cài C++/API mới, không sửa `Region_S`/`NpcS`/`settings`/map/client, không nạp map mới.

### Thay đổi code (chỉ test + báo cáo)

- `bins/gameserver/src/lua_vm.rs::tests::t2_cities_loaded_world_talker_scripts_all_exist_and_run_main`: bỏ `NOT_YET_COVERED` và `CITIES`; thu mọi world nạp được có NPC `kind=3` script khác rỗng; assert **39** talker world, **517** distinct script, sau 7 `NOT_YET_PORTED` còn **510** script chạy `main`; thêm hằng `NO_DIALOG_OR_SHOP_EXCEPTIONS` gồm **9** đường dẫn trên (assert còn được tham chiếu, file tồn tại, và khi chạy `main` phải không ra dialog/shop), còn lại **501** script phải ra dialog hoặc shop; chạy `main` cho cả 510 script và báo lỗi theo từng script. Sweep `Sale(<id>)` bắc cầu Include mở rộng trên 501 script checked vẫn chỉ loại trừ `Sale(97)` chết; các shop mới gặp thêm `Sale(37/38/39)` của Ba Lăng đều có hàng.
- `bins/gameserver/src/listen.rs::tests::t2_allworlds_songjin_medic_talks_and_declines_over_protocol` (mới): NPC thật ngoài `CITIES` world 44 `\script\missions\宋金战场PK战\宋军军医.lua` (template 55, UTF-8+BOM, sẵn trong repo) qua `load_npcs_from_real_maps` + `npc_by_script_in`, nhân vật `cur_camp=1`, `cash=1234`; `talk` nhận đúng `dlg_text` gốc trong script `Tráng sĩ nên mua ít thương dược phòng thân! Chiến trường sinh tử khó lường!` + option `Mua thuốc`/`Không mua` + `ok talk`; `choose 1` trả `ok choose`, không fail/warp/shop, vị trí/tiền/camp/task/túi/`active_sale` không đổi; talk lại `choose 0` mở `shop 53`, `active_sale == Some(53)`, assert `!world.item_catalog.shop_goods(53).is_empty()` và state không đổi. Ngoài ra test cũ `faction_home_trainers_teach_by_level_over_protocol_with_real_map_npcs` đã phủ giao thức 2 NPC ngoài `CITIES` (world 60 `twnpc02`, world 84 `wdnpc02`) nên không cần thêm test protocol cho các script khác.

### Kết quả kiểm chứng / hồi quy

- `cargo test -q -p gameserver t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` PASS; `cargo test -q -p gameserver t2_allworlds_songjin_medic_talks_and_declines_over_protocol` PASS.
- `cargo test -q --workspace` PASS: client 97, gameserver **294** (293 cũ + 1 test protocol mới), protocol_persistence 16, các crate khác 7 + 2 + 1 + 14 + 10; 0 failed. Toàn bộ test cũ xanh nguyên văn (chỉ đổi/khẳng định lại test talker all-worlds và thêm 1 test protocol; không đổi kỳ vọng test khác).
- Gate `~/harness/gates/verify.sh .`: PASS (chạy ở bước riêng trước commit).

Commit local-only, chưa push.

## M-playtest-recheck — chạy lại playtest một lệnh trên HEAD sau các lát T2-*/M-*

- **HEAD kiểm**: `28b396d78` (nhánh `dev`, ahead origin 72 commit; chỉ commit local, không push).
- **Môi trường**: `git status` trước chạy chỉ có thư mục untracked sẵn từ trước `Claude outputs/`; `data/server.sqlite` thật không bị script đụng tới — SHA-1 `4ca61607a0d6be01da8bdd71d478597b85e775fb`, mtime `Dec 15 05:00:58 2026`, giữ nguyên trước/sau hai lần chạy. `run.sh` dùng `mktemp -d` + `JX_DB_PATH` cho DB tạm, cổng 0, `JX_DEV=1` chỉ tiến trình server, dọn process/temp qua `trap cleanup EXIT`.
- **Lần chạy đầu** (`bash scripts/playtest/run.sh`): **PASS toàn bộ** ngay lần đầu, không bước nào fail:
  - `PASS a` (world 53, pos 50432,100864, series 1, level 1) → `PASS b.1` 梅花鹿 lv1 +45 exp 0→45 → `PASS b.2` 梅花鹿 lv1 +45 exp 45→90 → `PASS b.3` 白猪 lv4 +60 level 1→2 exp 90→50 → `PASS b`
  - `PASS c` (addexp dev lên level 10, cash 500)
  - `PASS d` (nhập Đường Môn, warp 25 127424 167520, skills [1,2,43,44,45,46,53]) → `PASS e` (quit/relog giữ world 25, 唐门, cùng tập skills)
  - `PASS f0` (trap 唐门to成都 tid 0x64a27863, 54 ô) → `PASS f` (warp 11 103168 173856)
  - `PASS g` (xa phu Thành Đô → Giang Tân warp 20 110400 195392, cash 500→400)
  - `PASS h` (thuyền phu Giang Tân → Ba Lăng warp 53 57696 100736, cash 400→0)
  - `PASS i` (梅花鹿 lv1 +27, exp 0→27, level 10→10) → `PASS summary: steps a b c d e f g h i all PASS`
- **Lần chạy nhắc lại** (DB tạm mới): PASS toàn bộ a–i với kết quả giống (b 3 kill 梅花鹿/梅花鹿/白猪, f0 54 ô, g/h warp và phí 100/400 y nguyên, i +27 exp); script idempotent, không còn tiến trình `gameserver` mồ côi hay temp dir của playtest sót lại.
- **Phán quyết**: không có hồi quy server thật và không có kỳ vọng playtest nào lệch so với hành vi engine/script hiện tại (các NPC/bản đồ tuyến tier 1 đi qua vẫn trả thoại/menu/phí/warp khớp `smoke.py`; các NPC thoại mới ở T2-*/M-* không chặn tuyến). **Không sửa `scripts/playtest/run.sh`, `smoke.py`, code engine, script, settings hay map** trong lát này.
- **Kiểm chứng**: `~/harness/gates/verify.sh .` → `[gate] kết quả: PASS`; `cargo test -q --workspace` → RC=0, 0 failed. Chỉ cập nhật tài liệu (`BAO_CAO.md` mục này + dòng trạng thái playtest/HEAD ở `HANDOFF.md`).

## M-chest1 — nền server rương chứa đồ (`储物箱` / `OpenBox`), schema v7

### 1. Kiểm kê / đối chiếu C++ gốc (chỉ đọc `original-jxonline-minhphung` + server1)

- **Đăng ký & thân `OpenBox`**: `original-jxonline-minhphung/shared/Core/Src/ScriptFuns.cpp:5096` đăng ký `{"OpenBox", LuaOpenBox}`; `ScriptFuns.cpp:1076-1084` chỉ lấy `nPlayerIndex`, **không đọc tham số nào**, rồi gửi 1 byte `(BYTE)s2c_openstorebox` cho client. Bản `server/LINUX/Engine/ScriptFuns.cpp` giống hệt.
- **Quét script API**: toàn repo `data/server/script` có 54 file nhắc `储物箱`, đúng 54 lần gọi `OpenBox()` (không tham số, không có script nào gọi `OpenBox(n)`/API Box/仓库/存储 khác). Quét read-only `server clone/server1/script` thấy 87 lần `OpenBox()` + một số script khác truyền tham số (`OpenBox(nValue)`, `OpenBox(1,nBoxIndex,nKeyIndex)`…), nhưng C++ `LuaOpenBox` bỏ qua hết tham số và luôn gửi cùng một `s2c_openstorebox` ⇒ bề mặt Lua cần port chỉ là `OpenBox()` không tham số/không return.
- **Gói protocol gốc**:
  - `s2c_openstorebox` là enum kế tiếp `s2c_syncstateeffect` (`server/LINUX/Core/KProtocolDef.h:140`), kích thước `sizeof(BYTE)` (`KProtocol.cpp:97`) — không payload.
  - Client nhận `OpenStoreBox` (`KProtocolProcess.cpp:447-450`) → `CoreDataChanged(GDCNI_OPEN_STORE_BOX)`; `KUiStoreBox::OpenWindow/UpdateData` (`client/S3Client/Ui/UiCase/UiStoreBox.cpp:37-102`) lấy danh sách qua `GDI_ITEM_IN_STORE_BOX`; `CoreShell.cpp:993-1055` trả entry tiền `room_repository` + mọi item có `nPlace == pos_repositoryroom` kèm h/x/y/width/height.
  - Tiền: `c2s_storemoney` (`KProtocolDef.h:274`) với `STORE_MONEY_COMMAND { BYTE ProtocolType; BYTE m_byDir; DWORD m_dwMoney; }` (`KProtocol.h:1299-1303`); server `KProtocolProcess::StoreMoneyCommand` (`KProtocolProcess.cpp:3671-3679`): `m_byDir != 0` rút (`room_repository -> room_equipment`), `== 0` gửi vào ngược lại, gọi `KItemList::ExchangeMoney` (`KItemList.cpp:1163-1190`). Không phí; `KInventory::AddMoney` (`KInventory.cpp:251-257`) chỉ từ chối nếu tổng < 0, không có trần tường minh (int 32).
  - Item: không có packet rút/gửi rương riêng; client kéo thả sinh `c2s_playermoveitem` (`PLAYER_MOVE_ITEM_COMMAND` 7 byte `KProtocol.h:581-591`, gửi ở `KProtocol.cpp:356-372`), server `KProtocolProcess.cpp:3436-3441` → `KPlayer::ServerMoveItem` (`KPlayer.cpp:3782-3805`) → `KItemList::ExchangeItem` nhánh `pos_repositoryroom` (`KItemList.cpp:1449-1490`). Client map `UOC_STORE_BOX` ↔ `pos_repositoryroom` (`CoreShell.cpp:1276-1279,1369-1370`), tiền vào/ra `GOI_MONEY_INOUT_STORE_BOX` (`CoreShell.cpp:1132-1155`).
- **Lưu trữ & phạm vi**:
  - Mỗi nhân vật chỉ có **một rương duy nhất** `room_repository` (`GameDataDef.h:65-74`), kích thước **6×10 = 60 ô** (`GameDataDef.h:91-93`, khởi tạo `KItemList.cpp:531`), không có box index theo script.
  - Item rương nằm chung danh sách item nhân vật với `nPlace = pos_repositoryroom` (`KItemList.cpp:193-197,362-366`), được save/load qua `SavePlayerItemList`/`LoadPlayerItemList` (`KPlayerDBFuns.cpp:822-875,422-560`, field `ilocal`), tiền rương lưu ở `TRoleData::BaseInfo.isavemoney` (`KPlayerDBFuns.cpp:768-771`, load `356-360`).
  - Không xếp chồng/merge: `KInventory::PlaceItem` (`KInventory.cpp:57-118`) từ chối mọi ô đã có item; khối `CanStack/Stack/HoldItem` bị comment. Item có footprint width×height (ô bị chiếm theo kích thước), nhưng model Rust hiện là danh sách phẳng nên lát này giữ **60 item phẳng** cho rương (tương thích model túi 30 phẳng sẵn có; footprint ô là backlog ghi dưới).
  - Không có giới hạn số lần, không phí gửi/rút; tiền gốc không cap ngoài int32/non-negative.

### 2. Thiết kế đã cài (server Rust)

- **Schema v7** (`bins/gameserver/src/store.rs`): thêm cột `characters.storage TEXT NOT NULL DEFAULT '[]'` (JSON `Vec<ItemInstance>`) và `characters.storage_cash INTEGER NOT NULL DEFAULT 0 CHECK (storage_cash >= 0)`; `PersistedCharacter` thêm `storage`/`storage_cash`; `validate_snap` kiểm `storage.len() <= 60` (`STORAGE_CAPACITY` trong `item.rs`), `storage_cash >= 0`, và uid không trùng trên cả `bag + equipped + storage`. Migration `init_schema`: mọi nhánh `0/1/2/3/4/5/6 → 7` thêm cột thiếu (mặc định rỗng/0), nhánh `7 => Ok(())`; `create_character`/`save_core`/`load_character` ghi/đọc đủ 2 cột. `SqliteStore` file tạm reopen giữ nguyên storage; `load_role` gom uid storage vào `next_uid` và nạp lại `stats.storage`/`stats.storage_cash`.
- **`OpenBox` / outcome**: `ScriptOutcome` thêm `open_box: bool`; `cb_open_box` (`lua_vm.rs`) đặt `open_box = true`, bỏ hẳn message `"Tính năng rương chứa đồ chưa mở."` và bỏ qua tham số như C++. `Role` thêm `active_box: bool` (mặc định false, không persist), xoá khi warp/đổi map/dùng Thổ Địa Phù/mở dialog/relog (**M-chest3 bổ sung:** xoá ngay khi chết/hồi sinh, khi mở `Sale`/`openshop`, khi talk/choose/obj script không còn mở rương, và khi `move`/`jump` ra khỏi `EXEC_DISTANCE = 200` so với vị trí mở rương — lưu runtime `Role.box_pos`, không persist; xem mục M-chest3 cuối file). `emit_script_outcome` khi `open_box` đặt `active_box=true` và phát dòng protocol mới:
  - `box <storage_cash>\n` — mở bảng/đặt lại trạng thái + tiền rương (giống `shop <id>` bắt đầu bảng),
  - `boxitem <idx> <16 protocol fields như bag>` cho từng item trong rương,
  - `box_end\n` — kết thúc bảng.
  Khi gửi/rút item cũng phát lại `box`/`boxitem`/`box_end` + `inv_lines` (`eq`/`bag`/`inv_end`); khi gửi/rút tiền phát `stat_line` (cập nhật `cash=`) + `box`/`box_end`. Ở M-chest1 client Bevy chỉ forward các prefix đã biết nên tự bỏ qua các dòng mới, không crash — **không sửa client ở M-chest1**; M-chest2 đã forward/parse `box`/`boxitem`/`box_end` và thêm panel rương (xem mục M-chest2).
- **Lệnh protocol mới** (`listen.rs`, tên khớp style `buy/sell/use`):
  - `boxput <uid>`: rút 1 item khỏi `bag` đưa đúng object (cùng uid) vào `storage`; fail `no_box` nếu chưa mở rương / `no_item` nếu không có trong túi / `box_full` nếu rương đủ 60 / `save_failed` rollback.
  - `boxget <uid>`: rút đúng object khỏi `storage` về `bag`; fail `no_box`, `no_item`, `bag_full` nếu túi đủ 30 (kiểm trước khi gỡ, không mất item), `save_failed` rollback.
  - `boxcashput <amount>`: chuyển tiền `cash -> storage_cash`; fail `no_box`, `bad_amount` nếu amount <= 0 (hoặc không parse được trả usage), `not_enough_cash` nếu cash < amount, `amount_overflow` nếu cộng vượt i32, `save_failed`.
  - `boxcashget <amount>`: chuyển `storage_cash -> cash`; fail `no_box`, `bad_amount`, `not_enough_cash` nếu storage_cash < amount, `amount_overflow`, `save_failed`.
  - Mọi lệnh clone-before → mutate → `commit_change` (persist `save_core` đủ bag/storage/cash/storage_cash; lỗi lưu khôi phục nguyên `Role`), giữ invariant không nhân/mất item (uid giữ nguyên, không stack/merge theo gốc).

### 3. Test chứng minh

- Store (`bins/gameserver/src/store.rs`):
  - `store::tests::sqlite_migration_v6_to_v7_adds_storage_with_empty_defaults`: fixture DB tạo tay `user_version=6` (có bag/tasks/lead_exp/lead_level/repute), mở `SqliteStore` ⇒ version 7, dữ liệu cũ nguyên vẹn, `storage` rỗng/`storage_cash=0`; save storage item + tiền, đóng/mở lại giữ nguyên.
  - `store::tests::sqlite_file_reopen_persists_storage_items_and_money`: file SQLite tạm save→close→reopen cho 2 storage item + `storage_cash=12345`.
  - `assert_store_roundtrip` (chạy cho cả `InMemoryStore` và `SqliteStore`): storage item + tiền roundtrip, reject `storage` >60, `storage_cash < 0`, uid trùng giữa bag và storage.
  - Các test migration cũ (v1/v3/v4/v5→…) cập nhật assertion version 6→7, giữ nguyên kiểm dữ liệu cũ + default rỗng/0.
- Protocol (`bins/gameserver/src/listen.rs`):
  - `listen::tests::chest_open_box_put_get_items_and_cash_over_protocol`: dùng obj thật world 37 `汴京-储物箱1`; trước khi mở cả 4 lệnh `fail no_box`; `obj` thật mở rương (`box 0\nbox_end`, `active_box=true`, `rev_pos=(37,23)`, không còn message stub); `boxput 1001` đưa đúng 1 bản từ bag sang storage + persist DB; put trùng `fail no_item`; `boxget 1001` trả đúng 1 bản về bag, get lại `fail no_item`; `boxcashput/get` biên 0/âm/vượt số dư, số dư cộng trừ khớp `cash`/`storage_cash`, overflow `amount_overflow`.
  - `listen::tests::chest_rejects_full_storage_and_full_bag_without_losing_items`: obj thật world 25 `西南北区-唐门-储物箱1`; rương 60 item ⇒ `boxput` `fail box_full` không đổi bag/storage; túi 30 item ⇒ `boxget` `fail bag_full` không gỡ item khỏi rương.
  - `listen::tests::chest_storage_persists_across_sqlite_relog`: `SqliteStore` file tạm, gửi/rút item + tiền qua protocol, logout, mở lại file DB + relog thật ⇒ còn đúng 1 item trong rương, 1 trong túi, tiền 600/400, `active_box=false`; mở lại rương obj thật phát `box 400` + `boxitem 0 3001`, rút về bag đủ 2 uid không trùng/mất.
  - `listen::tests::chest_commands_roll_back_when_save_fails`: `FlakySaveStore` bật fail; cả `boxput/boxget/boxcashput/boxcashget` trả `fail save_failed`, bag/storage/cash/storage_cash trong RAM và DB giữ nguyên trước/sau (không mất/nhân item); tắt fail chạy lại thành công và persist đúng.
- Test cũ đã cập nhật (lý do: `OpenBox` không còn stub message mà mở rương thật theo C++ `LuaOpenBox`; test cũ khóa hành vi stub tạm thời):
  - `obj3_ported_sign_storage_and_citywar_scripts_run_over_protocol`: kỳ vọng `box 0\nbox_end\n` + `active_box=true` + `rev_pos (11,5)`, không còn message stub.
  - `obj3_ported_tangmen_stele_task_and_chest_scripts_run_over_protocol`: kỳ vọng `box 0\nbox_end\n` + `active_box=true` + `rev_pos (25,15)`.
  - `obj4_new_map_prop_chests_run_over_protocol`: cả 2 rương world 103/115 kỳ vọng `box 0\nbox_end\n` + `active_box=true` + `rev_pos` giữ nguyên.
  - `tangmen_map_objs_load_from_real_data_including_the_two_portal_instances`: kỳ vọng rương mở thật `box 0\nbox_end\n` + `active_box=true`, `state_sig` (stats) vẫn không đổi; không nới lỏng assertion cũ nào khác.
- Hồi quy: `cargo test -q --workspace` PASS (client 97, gameserver 300 = 294 cũ + 2 test store + 4 protocol rương mới, protocol_persistence 16, các crate khác 7+2+1+14+10; 0 failed); gate `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit.

### 4. Backlog còn lại

- **Client Bevy UI rương chứa đồ**: M-chest1 để ngỏ panel `UiStoreBox` tương đương gốc (khi đó client bỏ qua line mới an toàn, không crash); **M-chest2 đã hiện thực** forward/parse `box`/`boxitem`/`box_end`, state rương trong `InventoryState`, panel “Rương đồ” 6×10 ô icon + tiền rương/tiền nhân vật, click túi → `boxput` / click rương → `boxget`, 2 nút “Cất hết tiền”/“Lấy hết tiền” (`boxcashput`/`boxcashget`), đóng khi dialog/warp/mất kết nối/relog, và 3 test client mới (chi tiết mục M-chest2; server + protocol giữ nguyên). Còn lại: ô nhập số tiền tùy ý (hiện chỉ all-in), tooltip chi tiết như bag, kéo thả.
- **Grid footprint 6×10**: gốc `KInventory` chiếm ô theo width×height item; Rust hiện giới hạn phẳng `STORAGE_CAPACITY = 60` (khớp model túi 30 phẳng), chưa mô phỏng kích thước ô/tọa độ (x,y) trong rương; panel M-chest2 hiển thị đủ 60 ô phẳng 6×10 nhưng chưa vẽ footprint item.
- **Tương tác đầy đủ**: chưa có stack/merge (gốc cũng đã tắt stack trong `KInventory::PlaceItem`, nên hiện đúng là không merge), chưa có phí/giới hạn tiền đặc biệt (gốc không có), chưa đồng bộ `s2c_syncitem`/`s2c_removeitem` từng item kiểu C++ (dùng bảng `box/boxitem/box_end` + `inv_lines` toàn bộ như convention repo), **M-chest3 đã đóng `active_box` phía server khi chết/hồi sinh, mở `Sale`/`openshop`, talk/choose/obj không còn mở rương, và `move`/`jump` xa quá `EXEC_DISTANCE = 200` so với vị trí mở rương (hoặc đổi world)**; client M-chest2 vẫn đóng theo dialog/warp/mất kết nối/relog (không sửa client, nên khi đi xa server sẽ trả `fail no_box` còn panel client tự đóng ở dialog/warp kế tiếp — xem mục M-chest3), chưa kéo thả item (hiện click).
- Không nạp map mới, không sửa script/settings/Region_S, **M-chest1 không sửa client Bevy**; M-chest2 chỉ sửa client + test, không đổi server/schema, không đổi hành vi mission/scheduler/death/AddItem/potion/M-mgr3.

## M-chest2 — UI rương chứa đồ phía client Bevy

### 1. Phạm vi & quyết định

- Chỉ sửa client: `bins/client/src/inv_ui.rs`, `bins/client/src/main.rs`; **không sửa server** (M-chest1 đã phát đủ `box <storage_cash>` → `boxitem <idx> <16 fields>` → `box_end` khi `OpenBox`, và phát lại đủ `box*` + `inv_lines`/`stat_line` sau `boxput`/`boxget`/`boxcashput`/`boxcashget` — xem `bins/gameserver/src/listen.rs:3098-3237` và test `chest_open_box_put_get_items_and_cash_over_protocol`; client không cần cập nhật lạc quan, chỉ sync theo line server). Không đổi schema v7/script/settings/map/Region, không đổi mission/scheduler/death/AddItem/potion/M-mgr3.
- Giữ nguyên định dạng protocol và lệnh M-chest1: `box <i32>` (server phát `storage_cash` i32; client parse i64 tương thích), `boxitem <idx> <16 protocol fields giống bag>`, `box_end`, `boxput <uid>`, `boxget <uid>`, `boxcashput <amount>`, `boxcashget <amount>`; không thêm lệnh/dòng mới.
- Chọn **2 nút all-in** thay vì ô nhập số: codebase chưa có widget text input dùng chung cho panel (chat editor/dialog riêng) nên tránh phát minh input; nút “Cất hết tiền” gửi `boxcashput <cash nhân vật>`, nút “Lấy hết tiền” gửi `boxcashget <box_cash>`. Không gửi khi số ≤ 0 hoặc vượt `i32::MAX` (tránh `bad_amount`/`amount_overflow`). Panel vẫn hiển thị cả tiền rương lẫn ngân lượng nhân vật.

### 2. Hiện thực client

- **Net thread whitelist** (`bins/client/src/main.rs:1358-1360`): forward `box `, `boxitem `, `box_end`.
- **State + parse thuần** (`bins/client/src/inv_ui.rs`): `InventoryState` thêm `box_open: bool`, `box_cash: i64`, `box_items: Vec<ClientItem>`, `box_ready: bool`, `box_hovered`, `pending_box_put/get`, `pending_box_cash_put/get` (`:353-374`); `apply_box_protocol_line` (`:376-423`) parse `box <cash>` (set `box_open`, reset `box_items`/`box_ready`/hover — gửi lại `box` không nhân item cũ), `boxitem <idx> ...` (dùng lại `ClientItem::parse_fields`, ghi đè/append theo idx), `box_end` (đánh dấu `box_ready`), đồng thời đóng rương khi gặp `dlg_text `/`dlg_end`/`dlg_close`/`warp `; `close_box` (`:425-435`) xoá sạch state; `request_box_*`/`take_box_commands` (`:437-486`) tạo lệnh `boxput/boxget/boxcashput/boxcashget` đúng thứ tự.
- **Network handler** (`bins/client/src/main.rs:1443,1455-1460`): đóng rương khi mất kết nối/logout; gọi `apply_box_protocol_line` cho mỗi line, tự mở panel hành trang khi nhận `box <cash>` mới (để thấy cả túi + rương); `send_actions` gửi lệnh box qua `take_box_commands` (`:2061`). Thêm hint lỗi tiếng Việt cho `fail no_box`/`box_full`/`bad_amount`/`amount_overflow` (`:1747-1750`), bỏ qua log raw `ok box*`.
- **Panel rương** (`bins/client/src/inv_ui.rs`): spawn trong `spawn_inventory_panel` (`:595`, panel box `:917-1022`) cạnh panel hành trang (left 346, cùng style `daojumianban.spr`, kích thước 214×474); lưới 6×10 = 60 ô 24px (`box_cell_pos` `:46-51`) vẽ icon + hover hiện tên/cấp (`sync_box_ui` `:1184-1286`), tiêu đề `Rương đồ (x/60)`, `Rương: N lượng`, `Ngân lượng: M`, hướng dẫn, 2 nút tiền. Chỉ cập nhật node/text/icon khi panel đang mở và theo pattern query mutation sẵn có (không rebuild entity mỗi frame).
- **Click item**: `bag_click_action`/`box_click_action` (`inv_ui.rs:145-164`) — box mở thì click bag trả `BoxPut(uid)` thay vì `Use`/`Equip` cũ; click ô rương trả `BoxGet(uid)`. `update_inventory_ui` dùng action này (`:1099-1111`); `update_box_ui` (`:1128-1182`) xử lý hover/click ô rương + 2 nút tiền; đăng ký system (`main.rs:974`). Box đóng giữ nguyên hành vi `bag_click_equips` cũ.
- **Tiền**: nút “Cất hết tiền” gọi `request_box_cash_put(stats.cash)`, nút “Lấy hết tiền” gọi `request_box_cash_get()` (`update_box_ui` `:1163-1172`), guard >0/≤i32::MAX trong `inv_ui.rs:453-467`; test chứng minh số 0/âm/overflow không tạo lệnh.

### 3. Test chứng minh

- Client mới (`inv_ui::tests`):
  - `box_protocol_lines_open_reset_fill_and_close_on_dialog_or_warp`: literal `box 123` + `boxitem 0/1 ...` + `box_end` → `box_open`/`box_cash`/`box_items`/`box_ready` đúng; gửi lại `box 0` reset danh sách (không tích lũy item cũ); `dlg_text ...` và `warp ...` đóng rương xoá sạch state.
  - `box_open_redirects_bag_click_and_box_click_requests_get`: box mở → click bag thuốc/trang bị đều ra `BoxPut(uid)`; box đóng → `Use`/`Equip` như cũ; click item rương → `BoxGet(uid)`.
  - `box_cash_transfer_buttons_emit_positive_commands_only`: `request_box_cash_put(400)` → `boxcashput 400`; `request_box_cash_get()` với `box_cash=250` → `boxcashget 250`; cash 0/âm/overflow không tạo lệnh; `boxput`/`boxget` tạo đúng lệnh; box đóng từ chối request.
- Hồi quy: `inv_ui::tests::bag_click_uses_medicine_and_equips_gear` và toàn bộ 97 test client cũ giữ nguyên xanh; `cargo test -q -p client` = **100 passed** (97 + 3 mới); `cargo test -q --workspace` PASS (0 failed); gate `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit.

### 4. Backlog còn lại

- **Grid footprint 6×10 trực quan**: panel hiện vẽ 60 ô phẳng 24px, chưa mô phỏng width×height/chiếm ô của item gốc.
- **Kéo thả**: hiện click bag → `boxput`, click rương → `boxget`; chưa kéo-thả item giữa hai panel.
- **Đồng bộ từng item kiểu C++**: dùng bảng `box`/`boxitem`/`box_end` + `inv_lines` toàn bộ như convention repo, chưa có `s2c_syncitem`/`s2c_removeitem` từng item.
- **Tự đóng rương phía server khi đi xa**: **M-chest3 đã cài** phía server (`Role.box_pos` + ngưỡng `EXEC_DISTANCE = 200`, cùng hằng giới hạn tương tác obj; chết/revive và mở `Sale`/`openshop` cũng đóng ngay) — xem mục M-chest3 cuối file. Client M-chest2 không đổi, vẫn đóng panel theo dialog/warp/mất kết nối/relog; còn backlog nhỏ (không chặn): client tự đóng panel ngay khi server từ chối `boxput`/`boxget` `fail no_box` hoặc khi tự `move` xa.
- **Ô nhập số tiền tùy ý**: hiện chỉ có nút all-in “Cất hết tiền”/“Lấy hết tiền”; muốn chuyển một phần cần ô nhập số dương có validate.
- **Tooltip chi tiết vật phẩm trong rương**: hiện hover hiện tên + cấp ở dòng info; chưa mở tooltip full thuộc tính như bag.

## M-chest3 — vòng đời rương chặt hơn (đóng theo chết/revive, Sale, rời vị trí, open_box ngoài talk)

### 1. Gap trước/sau (file:line)

- **Gap 1 — chết/revive chưa clear `active_box` ngay**: trước đây `revive_role` (`combat.rs`) chỉ đặt `pending_warp`/`save_pending`; `active_box` chỉ bị xoá khi `flush_pending` tiêu thụ `pending_warp` (và `hit_role`/`tick_role_poison` không đụng). Sau: thêm `Role::close_box()` (`bins/gameserver/src/listen.rs:65-69`) xoá `active_box=false` + `box_pos=None`; `revive_role` gọi ở `combat.rs:127`; `hit_role` gọi khi `life <= 0` ở `combat.rs:144-148`; `tick_role_poison` gọi khi độc chạm 0 máu ở `combat.rs:176-180`. Nhờ đó cả nhánh chết không có death script (revive ngay trong tick) lẫn nhánh có death script (deferred tới `settle_player_deaths`) đều đóng rương ngay tại tick chết, trước mọi `flush_pending`/warp.
- **Gap 2 — mở shop `Sale`/`openshop` và talk/choose/obj không dialog chưa clear**: trước đây `emit_script_outcome` (`listen.rs`) chỉ clear khi `outcome.dialog.is_some()`, còn nhánh `outcome.sale` chỉ set `active_sale`; `openshop` cũng chỉ set `active_sale`; script không dialog (chỉ `Msg2Player`/`SetTask`…) không clear. Sau: `emit_script_outcome` gọi `role.close_box()` cho mọi outcome trước khi áp phần mở rương (`listen.rs:1204-1206`), nhánh `outcome.sale` cũng gọi lại `role.close_box()` trước khi set `active_sale` + `shop_lines` (`listen.rs:1249-1253`), và lệnh dev `openshop` gọi `role.close_box()` (`listen.rs:3641-3642`). Mọi chỗ clear khác (warp `flush_pending`, `apply_target_writes` Warp, trap warp/bước move, talk/obj/choose khi snapshot đổi world/warped, timer warped, portal `use`) đều chuyển sang `role.close_box()` để xoá cả `box_pos`.
- **Gap 3 — `outcome.open_box` bị bỏ ở timer/script ngoài talk/obj/choose**: trước đây chỉ `emit_script_outcome` đọc `outcome.open_box`. Sau: tách helper `open_box_for_role(role)` (`listen.rs:1155-1159`) set `active_box=true`, ghi `box_pos=Some((role.world, role.x, role.y))`, trả `role.stats.box_lines()`; áp ở:
  - `emit_script_outcome` (`listen.rs:1254-1256`) — đường talk/obj/choose; `open_box` chạy sau dialog/sale nên nếu script vừa dialog/sale vừa `OpenBox` thì rương vẫn mở lại và phát `box/boxitem/box_end` sau `dlg_*`/`shop *`.
  - `tick_role_timers` (`listen.rs:1725-1728`): sau `commit_change` thành công, đẩy `box_lines().trim_end()` vào `role.pending_events`, lần lệnh kế tiếp `flush_pending` phát `box <cash>\nboxitem…\nbox_end\n` và `active_box=true` ngay trong tick.
  - `tick_mission_timers` (`listen.rs:1803-1830`): mission timer không có role gọi trực tiếp (`ScriptPlayerView.name` rỗng), nên áp `open_box` cho các nhân vật online thuộc danh sách player của mission (`missions.recipients(world_id, mission_id)`) và đang ở đúng world (`world_id == 0 || role.world == world_id`), cùng kiểm `character_id`; đẩy `box_lines` vào `pending_events` + `stat_dirty=true`. Lựa chọn này giữ đúng tính "outcome không bị mất" giống cách `Msg2MSAll` phát cho player mission; không mở cho role ngoài mission/khác world.
  - trap script trong lệnh `move` (`listen.rs:2367-2369`) phát `box_lines` ngay trong reply `move`.
  - NPC `OnDeath` trong lệnh `attack` (`listen.rs:2974-2984`) và `settle_poison_kills` (`listen.rs:772-787`) đẩy `box_lines` vào `pending_events` sau khi áp snapshot script.
  - **Chết người chơi (`settle_player_deaths`)**: phán quyết không mở rương khi đang settle death — `outcome.open_box` của `OnDeath` bị bỏ có chủ ý (nhân vật `life=0`), và `revive_role` gọi `close_box()` cuối cùng nên trạng thái cuối luôn đóng; không phát dòng `box` lúc đang chết/revive (tránh panel nhấp nháy rồi bị `warp` đóng). Test khoá hành vi này.
  - Script global `tick_system_time_tasks` không có role/player đích (giống C++ `LuaOpenBox` trả về khi `PlayerIndex <= 0`) nên giữ không áp.
- **Gap 4 — `move` đi xa rương**: thêm field runtime `Role.box_pos: Option<(i32, i32, i32)>` (`listen.rs:55`, khởi tạo `None` ở `load_role`, test literal `combat.rs`/`lua_vm.rs`; **không** thêm vào `PersistedCharacter`/schema/store, vẫn không persist). Khi `open_box_for_role` mở rương, ghi `(world,x,y)` lúc mở. Ở lệnh `move` sau khi áp snapshot trap (`listen.rs:2371-2375`) và lệnh `jump` sau khi đổi toạ độ (`listen.rs:2539-2543`): nếu `box_pos.world != role.world` hoặc `scene_dist(bx,by,role.x,role.y) > EXEC_DISTANCE` thì `role.close_box()`. Căn cứ ngưỡng: dùng đúng hằng sẵn có `EXEC_DISTANCE = 200.0` (`bins/gameserver/src/objects.rs:9`, giới hạn khoảng cách tương tác obj/`fail too_far` của `obj`) — không bịa ngưỡng mới; `warp`/portal/đổi world vốn đã clear từ trước nay xoá qua `close_box()`. Di chuyển trong bán kính ≤ 200 vẫn giữ rương mở và `boxput`/`boxget` chạy bình thường.
- **Gap 5 — kiểm `emit_script_outcome` với dialog + open_box**: giữ nguyên thứ tự cũ (dialog clear trước, rồi `sale` shop lines, cuối cùng `open_box` set `active_box=true` + phát `box/boxitem/box_end`), nên script vừa ra dialog vừa `OpenBox()` vẫn ra dialog rồi mở rương (client M-chest2 đóng box ở `dlg_text` rồi mở lại ở `box`). Thêm `close_box()` vô điều kiện trước khi xử lý outcome làm đóng rương cả khi talk/choose/obj không có dialog/sale/open_box.

### 2. Test chứng minh (mỗi gap có test phân biệt trước/sau)

- `listen::tests::chest_closes_on_death_revive_before_warp_and_death_script_open_box_stays_closed` (Gap 1 + Gap 3 death): mở rương obj thật world 37 (`汴京-储物箱1`) cho 2 role; role đối chứng sống vẫn `active_box=true` và `boxput 5002` ok; role chính có death script fixture `OnDeath(){ OpenBox() }`, bị quái thật đánh chết trong `tick_world_npcs_with_deaths`; ngay sau khi chết (deferred, chưa `settle_player_deaths`, chưa `flush_pending`, `pending_warp=None`) đã `active_box=false`; sau settle+revive vẫn `active_box=false`, `box_pos=None`, `pending_warp=Some`, không có line `box 0`/`box_end` nào trong `pending_events`, `boxput 5001`/`boxget 5001` đều `fail no_box` (fail-before ở bản cũ vì `active_box` còn true tới lúc flush warp).
- `listen::tests::chest_closes_when_shop_sale_opens_and_reopens_normally` (Gap 2): mở rương thật; NPC fixture `main(){Sale(10)}` qua lệnh `talk` (không dialog) ⇒ reply có `shop 10`, `active_box=false`, `box_pos=None`, `active_sale=Some(10)`, `boxput 5101` `fail no_box`; khôi phục root thật mở lại rương `obj` ⇒ `box 0\nbox_end` và `boxput 5101` ok; `command_with_dev("openshop 10", true)` cũng đóng rương ⇒ `boxput` `fail no_box`; cuối cùng NPC fixture `main(){Msg2Player('hi')}` (talk không dialog/không sale) cũng đóng rương. Fail-before vì trước sửa nhánh `sale`/dialog-less không clear `active_box`.
- `listen::tests::role_timer_open_box_opens_box_and_emits_protocol_lines` (Gap 3 role timer): fixture timer `OnTimer(){OpenBox(); StopTimer()}` + `RoleTimer` id 9 deadline 110; `tick_role_timers` ⇒ `active_box=true`, `box_pos=(53,50432,100864)`, timer dừng; lệnh `npcs` kế tiếp flush ra `box 0\nbox_end\n`; `boxput 5201` ok. Fail-before vì `tick_role_timers` bỏ `outcome.open_box` (`active_box=false`, không có box lines).
- `listen::tests::mission_timer_open_box_opens_box_for_mission_players_in_world` (Gap 3 mission timer): fixture mission timer `OnTimer(){OpenBox(); StopMissionTimer(1,9)}`; 2 role cùng mission, một ở world 53 một ở world 25; `tick_mission_timers` ⇒ role world 53 `active_box=true`, `box_pos=(53,50432,100864)`, role world 25 không đổi; lệnh `npcs` flush ra `box 0\nbox_end\n`; timer dừng. Fail-before vì `tick_mission_timers` không xử lý `outcome.open_box`.
- `listen::tests::moving_far_from_box_closes_active_box_but_near_move_keeps_it` (Gap 4): mở rương thật world 37, `box_pos=(37,cx,cy)`; `move` tới ô đi được cách ≤200 ⇒ `active_box` vẫn true, `boxput 5301` ok; `move` tới ô cách >200 (`EXEC_DISTANCE`) ⇒ `active_box=false`, `box_pos=None`, `boxput 5302` `fail no_box`; teleport về chỗ rương + `obj` mở lại bình thường, `boxput 5302` ok. Fail-before vì `move` cũ không clear `active_box`.
- Hồi quy xanh nguyên văn: toàn bộ test chest M-chest1 (`chest_open_box_put_get_items_and_cash_over_protocol`, `chest_rejects_full_storage_and_full_bag_without_losing_items`, `chest_storage_persists_across_sqlite_relog`, `chest_commands_roll_back_when_save_fails`), `obj3_*`/`obj4_*` chest, M-songjin3/4 e2e (`songjin_player_death_scripts_run_before_revive...`, `songjin_close_mission_resets_and_warps_each_online_player_from_every_script_entry`, `songjin_timer4_early_cancel_game_over...`, `death_script_settle_holds_accounts_lock_until_revive_completes`), timer/potion/M-mgr3, `inv_ui::tests` 3 test box client; `cargo test -q --workspace` PASS: client 100, gameserver 305 (300 cũ + 5 test M-chest3), protocol_persistence 16, các crate khác 7+2+1+14+10; 0 failed. Gate `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit.

### 3. Backlog còn lại

- **Client đóng panel rương khi server tự đóng do đi xa**: không sửa client ở M-chest3; server trả `fail no_box` cho `boxput`/`boxget`/`boxcash*` sau khi `move`/`jump` xa quá 200 hoặc mở shop/chết, còn panel M-chest2 chỉ tự đóng theo dialog/warp/mất kết nối/relog. Có thể thêm ở lát client sau: đóng panel khi nhận `fail no_box` hoặc khi người chơi tự move (nếu muốn phản hồi ngay không chờ warp/dialog).
- Không đổi schema DB (vẫn v7, `box_pos` chỉ runtime), không đổi format/tên 4 lệnh `box*` và 3 line `box`/`boxitem`/`box_end`, không sửa script/settings/map/Region/client, không đổi logic mission/scheduler/death ngoài điểm xử lý `open_box`/clear.


## M-vi-cities — kiểm kê + phủ Việt hoá hội thoại NPC 25 world CITIES

### 1. Kiểm kê trước sửa (HEAD `b0788fe38`, overlay 609 mục)

- **Phạm vi**: 25 world CITIES = `1, 11, 13, 20, 25, 37, 49, 54, 55, 59, 61, 62, 78, 80, 81, 85, 86, 87, 91, 101, 103, 115, 131, 154, 183` (đúng danh sách `CITIES` trước M-talker-allworlds, suy lại từ `world::load_worlds` + `region::load_map` + NPC `kind=3` script khác rỗng). **463 script talker distinct** (475 lượt tham chiếu theo world, có script dùng chung giữa nhiều world), trong đó 7 đường dẫn `NOT_YET_PORTED` của test `t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` chưa có file trong repo (Dã Tẩu, Lễ Quan, `bwmanager_chengdu`, `trnpc08`, `trnpc09`, `twnpc10`, `路人_郦秋水`). Quét thêm **31 file Include/helper** reachable từ 463 script (tổng 494 file; verifier đếm lại đủ 31 helper, gồm cả Include dài ngoặc vuông `[[]]` và các script Ba Lăng được Include); helper có 203 chuỗi Hán hiển thị distinct, tất cả đã được overlay 609 mục phủ sẵn, 0 thiếu.
- **Cách tách chuỗi hiển thị**: lexer Lua bỏ comment, giải GB18030/UTF-8-BOM, lấy literal nằm trong call hiển thị (`Say`, `Talk`, `Msg2Player`, `Msg2MSAll`, `Msg2Faction`, `AddGlobalCountNews`, `Msg2All`, `Msg2Team`); đối chiếu từng chuỗi qua đúng thuật toán `ViOverlay::translate` (khóa dài nhất khớp trái→phải, không dịch lại phần đã chèn). Loại 39 giá trị Hán không tới client (định danh phái `唐门`/`峨嵋派`/`武当派`/`天忍教`/`少林派`/`丐帮`/`昆仑派`/`翠烟门`/`五毒教`, tên item trong `HaveItem`/`DelItem`/`AddEventItem`, đường dẫn `Include`). Tổng literal Hán chưa phủ trước sửa = 323 unique = **284 chuỗi hiển thị** + 39 định danh/đường dẫn.
- **Tổng trước sửa**: toàn 25 world có **446 chuỗi Hán hiển thị distinct** (chưa kể 203 chuỗi trong helper Include); overlay 609 mục phủ **162**, còn thiếu **284 distinct** (303 lượt theo world: Dương Châu 94, Tương Dương 133, Nam Nhạc 27, Đào Hoa Nguyên 9, Giang Tân 40). Các world 1 Phượng Tường, 11 Thành Đô, 25 Đường Môn, 37 Biện Kinh, 101 Đạo Hương (nhờ helper Ba Lăng), 13 Nga My, 49 Thiên Nhẫn, 59/61/62/81/85/86/87/91/103/115/131/154/183 còn **0 chuỗi Hán hiển thị chưa phủ** (script port Việt hoặc đã có khóa overlay; riêng 1/11/37/101 còn 0 chuỗi hiển thị Hán, chỉ còn đường dẫn/định danh).
- **Chuỗi tiếng Việt sót Hán tự**: 0 trong toàn bộ bản dịch overlay trước/sau và 0 literal chứa cả dấu tiếng Việt lẫn Hán tự trong 463 script; không phải sửa trực tiếp script nào.

### 2. Nguồn bản dịch & thay đổi

- **Nguồn server1 (chỉ đọc)**: cả 155 script có chuỗi hiển thị cần phủ (Dương Châu 60, Tương Dương 57, Nam Nhạc 15, Đào Hoa Nguyên 7, Giang Tân 16) đều có bản cùng đường dẫn ở `server clone/server1/script/...` (TCVN3, giải bằng bảng T3/`vi_overlay.rs`). 75 file có cấu trúc script trùng/tương ứng cao (≥0,95 token) được dùng/căn câu Việt server1; các file server1 khác phiên bản hoặc lời thoại khác nghĩa được **tự dịch sát nghĩa chuỗi Hán** (không thêm nội dung), giữ tên riêng/địa danh theo cách gọi repo: Phượng Tường, Biện Kinh, Tương Dương, Dương Châu, Thành Đô, Giang Tân, Đạo Hương, Võ Đang, Nga Mi, Thiếu Lâm, Cái Bang, Đường Môn, Côn Lôn, Thúy Yên, Ngũ Độc, Hoài Đông, Hán Thủy, Hiện Sơn, Phục Ngưu, Hỏa Lang Động...
- **`data/vi/overlay.tsv`**: thêm **284 mục** (609 → **893 mục**, 894 dòng gồm 1 chú thích). Không trùng khóa cũ/mới, không khóa rỗng/bản dịch rỗng, bản dịch không chứa Hán tự, không bản dịch nào chứa lại bất kỳ khóa overlay nào (không đệ quy); 18 khóa option giữ đúng callback sau `/` (`愿意/b`→`Đồng ý/b`, `愿意/a`→`Đồng ý/a`, `买/buy`→`Mua/buy`, `不帮忙/no`→`Không giúp/no`, `经过的地点/WayPointFun`→`Địa điểm đã qua/WayPointFun`, `回来的地点/TownPortalFun`→`Địa điểm trở về/TownPortalFun`, `我再找找/find`, `重新去火狼洞打出道袍/redo|redo1`, `帮忙修补道袍/ok`, `好吧，我就跑一趟/yes`, `我还有别的事/no`, `在下还有别的事/no`, `送往成都的公文/a`, `送往凤翔的公文/b`...), tag `<color=Red>…<color>` giữ nguyên trong khóa và bản dịch; định danh item/đường dẫn không đưa vào overlay.
- Không sửa logic script Lua, `Region_S`, settings, map, client, schema hay engine code (chỉ thêm test `vi_overlay.rs` + `listen.rs`, `overlay.tsv` và tài liệu).

### 3. Bảng kiểm kê trước/sau theo world

| World | Tên | Script talker trỏ tới | Script thiếu file | Chuỗi Hán hiển thị distinct | Đã phủ trước (overlay 609) | Thiếu trước → sau | Thêm mới (lượt chuỗi) |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | Phượng Tường | 56 | 2 | 0 | 0 | 0 → 0 | 0 |
| 11 | Thành Đô | 65 | 3 | 0 | 0 | 0 → 0 | 0 |
| 13 | Nga My phái | 11 | 0 | 3 | 3 | 0 → 0 | 0 |
| 20 | Giang Tân Thôn | 23 | 0 | 190 | 150 | 40 → 0 | 40 |
| 25 | Đường Môn | 8 | 0 | 0 | 0 | 0 → 0 | 0 |
| 37 | Biện Kinh | 61 | 2 | 0 | 0 | 0 → 0 | 0 |
| 49 | Thiên Nhẫn Giáo tầng 3 | 9 | 2 | 3 | 3 | 0 → 0 | 0 |
| 54 | Nam Nhạc trấn | 15 | 0 | 32 | 5 | 27 → 0 | 27 |
| 55 | Đào Hoa Nguyên | 7 | 0 | 11 | 2 | 9 → 0 | 9 |
| 59 | Thiên Vương Bang | 14 | 0 | 0 | 0 | 0 → 0 | 0 |
| 61 | Thiên Vương Đại điện | 1 | 0 | 0 | 0 | 0 → 0 | 0 |
| 62 | Tẩm cung | 1 | 1 | 0 | 0 | 0 → 0 | 0 |
| 78 | Tương Dương | 57 | 0 | 140 | 7 | 133 → 0 | 133 |
| 80 | Dương Châu | 60 | 0 | 101 | 7 | 94 → 0 | 94 |
| 81 | Võ Đang phái | 6 | 0 | 0 | 0 | 0 → 0 | 0 |
| 85 | Thập Phương điện | 1 | 0 | 0 | 0 | 0 → 0 | 0 |
| 86 | Phụ Mẫu điện | 1 | 0 | 0 | 0 | 0 → 0 | 0 |
| 87 | Long Hổ điện | 1 | 0 | 0 | 0 | 0 → 0 | 0 |
| 91 | Mê cung Kê Quán động | 1 | 0 | 0 | 0 | 0 → 0 | 0 |
| 101 | Đạo Hương thôn | 36 | 2 | 0 (helper 203 đã phủ) | 0 | 0 → 0 | 0 |
| 103 | Thiếu Lâm phái | 7 | 0 | 0 | 0 | 0 → 0 | 0 |
| 115 | Cái Bang | 10 | 0 | 3 | 3 | 0 → 0 | 0 |
| 131 | Côn Lôn phái | 11 | 0 | 3 | 3 | 0 → 0 | 0 |
| 154 | Thúy Yên môn | 8 | 1 | 0 | 0 | 0 → 0 | 0 |
| 183 | Ngũ Độc Giáo | 5 | 0 | 0 | 0 | 0 → 0 | 0 |

- **Tổng**: 463 script distinct (475 lượt theo world, 7 đường dẫn chưa port), 446 chuỗi Hán hiển thị distinct trong talker script + 203 trong helper Include; trước 162+203 phủ / 284 thiếu → sau **446+203 phủ / 0 thiếu**; 284 mục overlay mới (303 lượt theo world do 19 khóa dùng chung giữa các world). **25/25 world CITIES đã phủ trọn chuỗi Hán hiển thị**; không còn world ưu tiên nào nợ (37, 80, 78, 1, 20, 101, 11, 25 đều 0 thiếu). Backlog ngoài lát: 7 script `NOT_YET_PORTED` (chưa có trong repo: Dã Tẩu, Lễ Quan, `bwmanager_chengdu`, `trnpc08`, `trnpc09`, `twnpc10`, `路人_郦秋水`), 14 world ngoài CITIES (đã phủ nốt 8 chuỗi còn lại ở mục M-vi-rest bên dưới), tên NPC trong `msg` combat từ `NpcS.txt` (đã đóng ở M-vi-npcnames: tên hiển thị NPC/quái, gồm `npcs` reply/nameplate và `msg` combat, phủ 838/838 tên từ server1; nội bộ `npc.name` vẫn giữ chữ Hán cho logic), các định danh item/phái/đường dẫn cố ý không dịch. **Cập nhật M-vi-itemnames (trạng thái hiện tại):** tên hiển thị vật phẩm (túi/trang bị/rương/shop/ground + msg server dựng) đã phủ qua `data/vi/item_names.tsv` (783 mục/827 template, 0 Hán); riêng định danh item dùng cho script `HaveItem`/`DelItem`/`AddEventItem`/`GetItemCount` vẫn giữ chữ Hán có chủ ý.

### 4. Test & kiểm chứng

- `vi_overlay::tests::city_overlay_entries_are_clean_and_cover_city_samples` (mới): đọc `data/vi/overlay.tsv`, assert **893** mục; không khóa rỗng/trùng, không bản dịch rỗng/chứa Hán tự, không bản dịch nào chứa khóa overlay nào (không đệ quy); mẫu dịch đúng ở 5 world mới phủ (80, 78, 54, 55, 20) + 4 khóa option giữ callback (`经过的地点/WayPointFun`, `愿意/b`, `不帮忙/no`, `买/buy`). (M-vi-rest nâng số khóa kiểm lên **901** mục và thêm 8 mẫu mới, xem mục M-vi-rest.)
- `listen::tests::city_xiangyang_boatman_speaks_vietnamese_options_over_protocol` (mới, giao thức thật): NPC thật world 78 `\script\中原南区\襄阳\襄阳\npc\襄阳_码头船夫1对话.lua` (duy nhất 1 instance, kind=3); `talk` trả `dlg_text Thuyền phu: Bọn thuyền công chúng ta bao đời...` + `dlg_opt 0 Đi thuyền` / `dlg_opt 1 Không đi` tiếng Việt, `run_no_han` không thấy Hán tự; `choose 1` chạy `OnCancel` → `dlg_text Thuyền phu: Không có tiền đi thuyền thì ngươi đi đường bộ vậy!`, `ok choose`, không warp, vị trí/tiền/task/túi giữ nguyên.
- `lua_vm::tests::t2_cities_loaded_world_talker_scripts_all_exist_and_run_main` (cũ, xanh nguyên văn): **39 world talker, 517 distinct script, 510 chạy `main`, 501 script dialog/shop, 9 ngoại lệ no-dialog**, 7 `NOT_YET_PORTED` — không đổi số/script/region.
- Toàn bộ test overlay cũ (`overlay_translates_say_text_options_talk_pages_and_messages`, `real_overlay_and_keys_in_repository_scripts`, `overlay_translations_are_not_retranslated`, `string_ids_*`, các test `city_*`/`baling*`/`hub_*`/`obj*`/`chest*`) xanh; `cargo test -q --workspace` PASS và gate `~/harness/gates/verify.sh .` PASS trước commit. Commit local-only, chưa push.

## M-vi-rest — phủ nốt 8 chuỗi Hán ngoài CITIES + sửa nit kiểm kê helper

### 1. Quét độc lập phạm vi toàn bộ 39 world + helper

- **Phạm vi**: 39 world nạp được có NPC `kind=3` script khác rỗng, suy lại từ `world::load_worlds` + `region::load_map` + `combat::build_npcs` trên dữ liệu thật (cùng logic test `t2_cities_loaded_world_talker_scripts_all_exist_and_run_main`): **517 script talker distinct**, trong đó **510 file hiện có** và 7 đường dẫn `NOT_YET_PORTED` chưa có trong repo (Dã Tẩu, Lễ Quan, `bwmanager_chengdu`, `trnpc08`, `trnpc09`, `twnpc10`, `路人_郦秋水`). Quét reachable Include từ 510 file talker hiện có: **22 file helper hiện có** (không kể talker trùng) + 4 Include cục bộ chưa có file (`twenemy06_2_default/utask_64`, `wdenemy06_default/utask_62` trong 2 script ngoại lệ no-dialog); tổng cộng **532 file hiện có** được quét (510 talker + 22 helper).
- **Cách quét**: lexer Lua ngoài repo bỏ comment, giải đúng GBK/UTF-8-BOM (`decode_gbk`), lấy mọi literal nằm trong call hiển thị (`Say`, `Talk`, `Msg2Player`, `Msg2MSAll`, `Msg2MSGroup`, `Msg2Faction`, `AddGlobalCountNews`, `Msg2All`, `Msg2Team`, `PutMessage`, `AddNote`), gồm cả option trong `Say`/bảng option; đối chiếu qua đúng `ViOverlay::translate`. Loại các literal Hán không tới client: đường dẫn `Include`, tên item trong `HaveItem`/`DelItem`/`AddEventItem`/`GetItemCount`, tên chiêu trong `HaveMagic`/`AddMagic`, định danh phái trong `GetFaction`/`SetFaction` (bao gồm `station.lua` option strings vốn đã có khóa overlay).
- **Kết quả trước sửa**: toàn 39 world + helper có **961 lượt literal Hán hiển thị / 666 chuỗi distinct**; còn **đúng 8 chuỗi distinct (8 lượt) chưa phủ**, tất cả ở 2 world ngoài CITIES: world 56 (2 chuỗi, 2 file) và world 68 (6 chuỗi, 1 file). Không phát hiện thêm chuỗi ngoài 8 chuỗi này.
- **Kiểm lại sau sửa**: áp overlay mới lên cùng 532 file reachable (510 talker + 22 helper) ⇒ **0 chuỗi Hán hiển thị chưa phủ**; kết luận “toàn bộ 39 world nạp được có talker + helper Include = 0 chuỗi Hán hiển thị chưa phủ” (còn 7 script chưa port; tên NPC/quái hiển thị đã phủ ở M-vi-npcnames, không còn ngoài phạm vi).

### 2. 8 chuỗi đã thêm vào `data/vi/overlay.tsv` (893 → 901 mục)

| World | File:line | Khóa gốc | Bản dịch | Nguồn |
|---:|---|---|---|---|
| 56 | `\script\两湖区\衡山派\衡山派\npc\衡山派_衡山弟子1对话.lua:5` | `衡山弟子：你是来拜访盟主的吗？他就在大厅里。` | `Đệ tử Hằng Sơn: Ngươi đến bái kiến minh chủ phải không? Ngài ấy ở ngay trong đại sảnh.` | server1 cùng đường dẫn (TCVN3) tương ứng, chuẩn hóa “Hằng Sơn”/“đại sảnh”, sửa thiếu khoảng trắng |
| 56 | `\script\两湖区\衡山派\衡山派\npc\衡山派_衡山弟子2对话.lua:5` | `衡山弟子：盟主和夫人情深爱重，膝下只有一个女儿，那可是个调皮的鬼精灵。` | `Đệ tử Hằng Sơn: Minh chủ và phu nhân tình sâu nghĩa nặng, chỉ có một cô con gái, mà lại là một tiểu quỷ tinh nghịch.` | server1 cùng đường dẫn (TCVN3) tương ứng |
| 68 | `\script\两湖区\天王帮\青螺岛\npc\twnpc11\twnpc11.lua:9` | `天王帮众：要回天王岛吗？本帮兄弟，坐船免费。` | `Thiên Vương bang chúng: Muốn về Thiên Vương Đảo không? Huynh đệ bản bang, đi thuyền miễn phí.` | server1 cùng đường dẫn khác phiên bản (`tianwang`, lời thoại khác) nên tự dịch sát nghĩa, giữ cách gọi “Thiên Vương Bang/Thiên Vương Đảo” |
| 68 | `\script\两湖区\天王帮\青螺岛\npc\twnpc11\twnpc11.lua:9` | `是/yes` | `Có/yes` | tự dịch, giữ callback `yes` |
| 68 | `\script\两湖区\天王帮\青螺岛\npc\twnpc11\twnpc11.lua:9` | `否/no` | `Không/no` | tự dịch, giữ callback `no` |
| 68 | `\script\两湖区\天王帮\青螺岛\npc\twnpc11\twnpc11.lua:11` | `坐/yes1` | `Đi/yes1` | tự dịch, giữ callback `yes1` (đối chiếu `不坐/no` → `Không đi/no`) |
| 68 | `\script\两湖区\天王帮\青螺岛\npc\twnpc11\twnpc11.lua:11` | `天王帮众：要回天王岛吗？不是本帮兄弟，坐船可不是免费的。` | `Thiên Vương bang chúng: Muốn về Thiên Vương Đảo không? Không phải huynh đệ bản bang, đi thuyền không miễn phí đâu.` | tự dịch sát nghĩa (server1 khác nội dung) |
| 68 | `\script\两湖区\天王帮\青螺岛\npc\twnpc11\twnpc11.lua:29` | `天王帮众：没钱还到处乱逛？` | `Thiên Vương bang chúng: Không có tiền còn đi lang thang khắp nơi?` | tự dịch sát nghĩa (server1 khác nội dung) |

- **`data/vi/overlay.tsv`**: thêm **8 mục** (893 → **901 mục**, 902 dòng gồm 1 chú thích), UTF-8 không BOM, LF, đúng TAB; không trùng khóa cũ/mới, không khóa/bản dịch rỗng, bản dịch không chứa Hán tự và không chứa lại bất kỳ khóa overlay nào (không đệ quy); 3 khóa option giữ đúng callback sau `/`.
- Không sửa logic script/engine/Region/settings/client/schema; nguồn `server clone/server1` chỉ đọc (không mở `accounts.txt`, không chạy binary). Chỉ sửa `data/vi/overlay.tsv`, test `vi_overlay.rs`, `BAO_CAO.md`, `HANDOFF.md`.

### 3. Test khóa regression & sửa nit tài liệu

- **Test cũ cập nhật** `vi_overlay::tests::city_overlay_entries_are_clean_and_cover_city_samples` (giữ nguyên tên): assert **901** mục; giữ toàn bộ kiểm không trùng khóa/rỗng/chứa Hán/không đệ quy; thêm 8 mẫu cho đúng 8 khóa mới (gồm 3 option `是/yes`, `否/no`, `坐/yes1`) bên cạnh các mẫu cũ.
- **Test khóa mới** `vi_overlay::tests::loaded_world_talker_and_helper_display_literals_translate_without_han`: tự dựng danh sách talker từ dữ liệu region thật (không hardcode danh sách script), assert **39 world talker**, **517 script distinct**; tự dò Include lồng nhau (cả `Include("...")` và `Include([[...]])`), giải GBK/UTF-8-BOM, lexer Lua bỏ comment, thu literal trong call hiển thị (`Say`/`Talk`/`Msg2Player`/`Msg2MSAll`/`Msg2MSGroup`/`Msg2Faction`/`AddGlobalCountNews`/`Msg2All`/`Msg2Team`/`PutMessage`/`AddNote`); assert quét ≥530 file (thực tế **532** = 510 talker hiện có + 22 helper), `helper_count == 22`, kiểm **>900 lượt literal Hán hiển thị** (thực tế **961 lượt / 666 distinct**) và sau `ViOverlay::translate` mọi kết quả không còn ký tự Hán (0 failure).
- **Nit tài liệu**: sửa `M-vi-cities` từ 26 → **31** helper Include và tổng 489 → **494** file; cập nhật câu trạng thái hiện tại ở `BAO_CAO.md` (bảng M6, khoảng trống tier 1) và `HANDOFF.md` (mục 5, 5.1, 6) lên overlay **901** mục, phủ toàn bộ 39 world talker + helper, đóng backlog “14 world ngoài CITIES/8 chuỗi còn lại”.
- **Kiểm chứng**: `cargo test -q --workspace` PASS, `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit; commit local-only trên `dev`, chưa push.
- **Cập nhật M-vi-itemnames (trạng thái hiện tại)**: định danh item trong `HaveItem`/`DelItem`/`AddEventItem`/`GetItemCount` vẫn giữ chữ Hán có chủ ý; tên hiển thị vật phẩm đã phủ riêng bằng `data/vi/item_names.tsv` (783 mục/827 template) ở túi/trang bị/rương/shop/ground và các `msg` server tự dựng (xem mục M-vi-itemnames bên dưới), không cần thêm khóa item vào `overlay.tsv`.

## M-vi-npcnames — Việt hoá tên hiển thị NPC/quái (838 tên)

### 1. Kiểm kê & đối chiếu server1

- **Nguồn repo**: `data/server/settings/NpcS.txt` (GBK, CRLF, header 88 cột, **455 dòng dữ liệu**); tên NPC/quái hiển thị trong game thực tế lấy từ `KSPNpc.name` trong `Region_S.dat` của từng map (439 tên distinct trên toàn bộ `Region_S.dat`; 383 tên map-only ngoài bảng template, gồm cả talker như `唐门侍卫`/`车夫`/`船夫`). `combat.rs::build_npcs` gán `name: s.name` từ bản ghi map; `build_dynamic_npc` (AddNpc) lấy `tpl.name` từ template. Không có tên người chơi trong danh sách `npc`.
- **Nguồn server1 (chỉ đọc)**: `server clone/server1/settings/npcs.txt` TCVN3 (CRLF, header 103 cột, **2576 dòng dữ liệu**; mẫu giải TCVN3 `§«` = `Đ`, hàng `东北虎` = `Đông Bắc hổ`, `华南虎` = `Hoa Nam hổ`). 87 cột chung với repo trừ `Name` (103−88 = 15 cột mới của server1: `AIMaxTime`, `*DamageBase`, `AuraSkillId/Level`, `PasstSkillId/Level`). Ngoài ra `server1/lang/vn/replacename_npc.txt` (GBK→TCVN3, **886 dòng dữ liệu / 885 source key unique** — 1 lặp `廖歧`, 1 dòng tab thừa cuối; đã giải bằng bảng T3, riêng byte `0xC1`=`Ả` cho `“映雪仙子”穆云慈`) là bảng thay tên hiển thị NPC phía client của server1, phủ **431/439** tên map của repo.
- **Kết quả đối chiếu 455 row repo vs 2576 row server1** (theo các cột dữ liệu còn lại, loại `Name`):

| Tiêu chí khóa | Khớp duy nhất | Mơ hồ | Không khớp |
|---|---:|---:|---:|
| Toàn bộ 87 cột chung trừ `Name` | 298 | 21 | 136 |
| 22 cột định danh (`Kind`, `Camp`, `Series`, `Treasure`, `HeadImage`, `ClientOnly`, `CorpseIdx`, `*Lum`, `NpcResType`, `ArmorType`, `HelmType`, `WeaponType`, `HorseType`, `RideHorse`, `*Frame`) | 401 | 42 | 12 |
| Điểm trùng tối đa trên 87 cột, chốt dòng cùng chỉ số | **430** | **25** (có dòng cùng chỉ số trong tập đồng hạng, 0 dòng lệch) | **0** |

- **Cách chốt**: server1/repo khác phiên bản cấu hình nên nhiều dòng lệch giá trị (ví dụ `AttackSpeed` 25 vs 18, `DropRateFile`, `LevelScript`, `Treasure`), nhưng thứ tự 455 dòng repository trùng khớp 1-1 với 455 dòng đầu server1. Với từng row repo `i`, chấm điểm trùng trên 87 cột chung với cả 2576 row server1: row cùng chỉ số `i` luôn là điểm cao nhất (min **69/87**, max **87/87**, trung bình **83,41/87**), `0` row có row khác điểm cao hơn; 430 row có max duy nhất, 25 row đồng hạng do trùng nhiều row server1 (như `黑叶猴` 7 row, `武当掌门` 2 row) — đều chọn row cùng chỉ số `i`. Do đó **455/455 template khớp** lấy tên Việt từ `npcs.txt`. Ví dụ tay: repo row 0 `东北虎` (Kind 0/Camp 5/Series 0/Treasure 1/CorpseIdx 43/NpcResType ani001) ↔ server1 row 0 `Đông Bắc hổ`; row 1 `华南虎` ↔ `Hoa Nam hổ`; row 42 `梅花鹿` ↔ `Hươu đốm`; row 43 `白猪` ↔ `Heo trắng`.
- **Bảng tên phát hành**: `data/vi/npc_names.tsv` (UTF-8, LF, 1 dòng chú thích + **838 mục** = 455 tên template + 383 tên map-only (56 tên là giao giữa 439 tên map và 455 template; 439 = 56 + 383); không trùng khóa, không rỗng, không còn CJK). Nguồn từng nhóm: 455 template lấy `npcs.txt` (ưu tiên hơn `replacename_npc.txt` ở 71 tên trùng; 26 tên khác case/khoảng trắng/từ đồng nghĩa giữ theo `npcs.txt`, ví dụ `东北虎`=`Đông Bắc hổ`); 383 tên map-only lấy `replacename_npc.txt` cho **379** tên + tự dịch sát nghĩa/Hán-Việt **4** tên thiếu cả hai nguồn server1: `陶侃`→`Đào Khản`, `妓女`→`Kỹ nữ`, `嫖客`→`Khách làng chơi`, `史铁嘴`→`Sử Thiết Chủy`. Chuẩn hoá khoảng trắng thừa/thiếu và sửa 1 lỗi gõ nguồn (`火堂堂主` row 134 `HỏacĐường`→`Hỏa Đường`; tsv có 2 key dùng `Hỏa Đường`), không đổi nghĩa từ gốc; không sửa `NpcS.txt`, `Region_S.dat` hay `data/client/settings/NpcS.txt`.

### 2. Cơ chế áp dụng (chỉ hiển thị, không đổi tên nội bộ)

- **Cấu trúc**: `vi_overlay.rs::NpcNames` (`load` đọc env `JX_VI_NPC_NAMES` hoặc mặc định `<data_root>/../vi/npc_names.tsv`; `parse` bỏ comment/trống, dòng `khóa<TAB>tên`; `get`/`display` tra khớp toàn tên, không khớp trả nguyên văn). Nạp vào `PlayerTables.npc_names: Arc<NpcNames>` (`player.rs`), báo trong `BootReport.npc_names` + log `vi npc names 838 entries`; `boot.rs`/`main.rs` giữ nguyên các trường log cũ.
- **Nơi áp dụng (chỉ điểm xuất hiển thị)**:
  - `listen.rs` reply `npcs`: field name gửi client dùng `npc_names.display(&npc.name).replace(' ', "_")` (giữ quy ước `_` để client split theo khoảng trắng; UTF-8 tiếng Việt có dấu).
  - `listen.rs` nhánh `attack` khi giết NPC: `msg Đánh bại {display_name}, nhận được ...` dùng tên Việt.
  - `listen.rs` `settle_poison_kills`: pending message `Đánh bại ..., nhận được ...` dùng tên Việt.
- **Không đổi**: `NpcInstance.name`, `NpcTemplate.name`, `PoisonKill.npc_name` (vẫn chữ Hán nội bộ cho `GetNpcName`/script/logic/`find_by_name`, test `add_npc` vẫn assert `added.name == "东北虎"`), template stats/combat, DB schema, `NpcS.txt`, `Region_S.dat`, script Lua. Tên nhân vật người chơi (`char`/`selectchar`/`listchars`) không đi qua `NpcNames` và người chơi không nằm trong `npcs` reply; test giao thức dùng nhân vật tên `东北虎` xác nhận giữ nguyên.
- **Client**: không cần sửa logic hiển thị — `bins/client/src/npcres.rs` chỉ đọc `NpcResType`/`StandFrame` từ `data/client/settings/NpcS.txt`, tên NPC/nameplate lấy từ dòng `npc` server gửi. Đã tách nhỏ `parse_npc_line` trong `bins/client/src/main.rs` (tương đương đoạn cũ: split khoảng trắng, `parts[11..].join(" ").replace('_', " ")`) và thêm test tên có dấu; không đổi hành vi client.
- **Chưa áp / backlog**: không còn đường protocol nào khác xuất tên NPC từ `npc.name` sau khi kiểm `grep` (talk không có field tên NPC; `npc` line combat chỉ id/state; obj name đã qua overlay). Tên obj `传送点`/`告示牌3` (từ `ObjData.txt`) từng là backlog riêng như ghi ở mục M-obj; **trạng thái hiện tại (M-vi-objnames):** đã đóng — bảng `data/vi/obj_names.tsv` phủ 99/99 tên Hán template (gồm `传送点`→`Điểm truyền tống`, `告示牌3`→`bảng cáo thị 3`) và dòng `obj` trong `npcs` dùng `world.player_tables.obj_names.display_with(&o.name, &vi)`, 0 ký tự Hán trên 57 world đã nạp. Nếu sau này thêm protocol in tên NPC (ví dụ bảng xếp hạng/kill log khác), cần gọi `world.player_tables.npc_names.display(...)` tại điểm xuất tương ứng. **Cập nhật M-vi-itemnames (trạng thái hiện tại):** tên hiển thị vật phẩm đã phủ bằng bảng riêng `data/vi/item_names.tsv` (783 mục/827 template, 0 Hán) ở `bag`/`eq`/`boxitem`/`goods`/`drop` + msg server dựng; định danh item nội bộ/script (`ItemTemplate.name`, `ItemInstance.name`, `HaveItem`…) vẫn giữ Hán có chủ ý.

### 3. Test & kiểm chứng

- **Map/nạp**: `vi_overlay::tests::npc_names_parse_skips_comments_and_display_falls_back` (parse bỏ comment/dòng hỏng, fallback tên gốc, thiếu file rỗng); `vi_overlay::tests::real_npc_names_cover_templates_and_map_names_without_han` (838 mục, 838 khóa không trùng, không bản dịch rỗng/CJK, mẫu `东北虎`→`Đông Bắc hổ`, `华南虎`→`Hoa Nam hổ`, `梅花鹿`→`Hươu đốm`, `白猪`→`Heo trắng`, `唐门侍卫`→`Đường Môn Thị Vệ`, `车夫`→`Xa phu`, `船夫`→`Thuyền Phu`, mọi 455 `Name` trong `NpcS.txt` đều có mục, đường dẫn mặc định đúng); `main.rs::boots_the_gameserver_tree` assert `npc_names.len() == 838`.
- **Client**: `client::parse_npc_line_keeps_vietnamese_name_and_fields` parse `npc 42 52148 97217 44 0 0 1 45 45 stand Hươu_đốm` và dòng talker `... Đường_Môn_Thị_Vệ`, giữ đúng id/x/y/template/level/hp/state, đổi `_`→khoảng trắng, tên có dấu đúng; `obj ...` không bị nhận nhầm.
- **Giao thức thật**: `protocol_persistence::baling_npcs_reply_localizes_display_names_but_keeps_player_name` — nhân vật tên `东北虎` giữ nguyên ở `selectchar`/`listchars`; `npcs 52148 97217 600 1200` (world 53 Ba Lăng) có `Hươu_đốm` + `Heo_trắng`, mọi dòng `npc` không còn Hán; `npcs 51623 101582 600` có talker `Đường_Môn_Thị_Vệ` không Hán; test cũ cập nhật kỳ vọng hiển thị nhưng vẫn so khớp đúng tên/kỳ vọng chặt: `find_deer` lọc đúng field `Hươu_đốm`; test săn quái lọc `Hươu_đốm`/`Heo_trắng`/`Kim_Miêu` và vẫn map về tên template Hán `梅花鹿`/`白猪`/`金猫` để đọc `ExpParam` oracle; `faction_survives_logout_and_restart` guard `Đường_Môn_Thị_Vệ`; test thợ rèn `Thợ_rèn`, dược sư `Ngô_Thần_Y`; 5 recruiter `Thiếu_Lâm_La_Hán`/`Ngũ_Độc_Tán_nhân`/`Thúy_Yên_Hoa_Sứ`/`Côn_Lôn_Hộ_Pháp`/`Đệ_tử_Cái_Bang`; xa phu `Xa_phu`; thuyền phu `Thuyền_Phu`.
- **Playtest**: `scripts/playtest/smoke.py` cập nhật `find_npc`/`find_monsters` giải `_`→khoảng trắng và tên Việt (`Đường Môn Thị Vệ`, `Xa phu`, `Thuyền Phu`, `Hươu đốm`/`Heo trắng`/`Kim Miêu`); `bash scripts/playtest/run.sh` chạy thật PASS a–i: b.1/b.2 `Hươu đốm` lv1 (+45 mỗi kill), b.3 `Heo trắng` lv4 (+60 lên lv2), i `Hươu đốm` lv1 (+27), cùng các bước nhập Đường Môn/trap/xa phu/thuyền phu.
- **Kiểm chứng cuối**: `cargo test -q --workspace` PASS; `~/harness/gates/verify.sh .` PASS (chạy ở bước riêng ngoài tail), không push. Commit local-only trên `dev`, chưa push.


## M-vi-objnames — Việt hoá tên hiển thị obj tương tác (99 tên template, 26 tên/285 instance interactive)

### 1. Kiểm kê trước sửa & đối chiếu server1

- **Cách nạp tên obj**: `objects.rs::build_objs` gán `ObjInstance.name = tpl.name` từ `ObjData.txt` theo `s.template` (cột `DataID`); bản ghi `KSPObj` trong `Region_S.dat` (section 3) **không có trường tên** nên **0 tên instance-only/override** từ map; template thiếu sẽ thành `name = ""`, `kind = Other`. Vì vậy mọi tên obj hiển thị đến từ template `ObjData.txt`.
- **Phạm vi thực tế** (python đọc `WorldSet.ini`/`MapList.ini` + `.wor` + toàn bộ `*_Region_S.dat` của 57 slot Loaded — 61 slot listed, thiếu `.wor` world 63/64/88/89; world 100 không có thư mục region): **286 instance obj**, trong đó **285 interactive** (Box/Prop có script path; 1 instance template 283 `亮银矿` world 78 không script, không gửi dòng `obj`), **26 template/tên distinct** (13 Box + 13 Prop).
- **Bảng phân loại nguồn & trước/sau** (quét đúng 26 tên distinct của 285 instance interactive trên 57 world đã nạp):

| Nguồn tên | Tên distinct (interactive) | Trước sửa còn CJK | Sau sửa còn CJK |
|---|---:|---:|---:|
| Template `ObjData.txt` theo `DataID` | 26/26 (toàn bộ 285 instance) | 0/26 tên, 0/285 instance | 0/26 tên, 0/285 instance |
| Instance-only override từ `Region_S.dat` | 0 | 0 | 0 |
| Tự dịch ngoài nguồn server1 | 0 | 0 | 0 |

- **Ghi nhận trước sửa (đối chiếu đề bài)**: tại HEAD trước lát này, `overlay.tsv` (901 mục) đã phủ đủ 26 tên interactive (23 khóa thêm ở M-obj3-name + 3 khóa cũ `灵芝`/`何首乌`/`紫烟玉佩`), nên quét `vi.translate(o.name)` trên **57 world đã nạp** thực tế đã còn **0 ký tự Hán** (không phải “phần lớn còn Hán” như giả định ban đầu). Vấn đề còn lại là 26/26 khóa nằm trong overlay dạng khóa ngắn có thể khớp chuỗi con giữa câu thoại khác (`vi.translate` thay theo prefix dài nhất), và overlay mới phủ 26 tên interactive / tổng 99 tên Hán template. Lát này chuyển sang bảng riêng và phủ đủ 99 tên Hán template.
- **`ObjData.txt` repo** (GBK, CRLF, 334 dòng = header + **333 template DataID 1..333**): **105 dòng có tên Hán** → **99 tên Hán distinct** (6 dòng lặp tên do `红药瓶`/`白药瓶`/`蓝药瓶` mỗi tên 3 DataID 18/307/310, 19/308/311, 20/309/312); 228 dòng còn lại là tên ASCII/định danh (`Body`/`enemy…`, `potionblue`, `ani…`). Toàn bộ 26 tên interactive đều nằm trong 99 tên Hán này.
- **`server1/settings/obj/objdata.txt` (chỉ đọc)**: TCVN3, CRLF, 478 dòng = header + **477 template DataID 1..477**; giải bằng đúng `TCVN3_TABLE` 74 byte của `vi_overlay.rs`. Đối chiếu `DataID`: **333/333** template repo (1..333) khớp đúng DataID, không thiếu; các dòng 1..333 không có byte ngoài bảng TCVN3 (3 dòng ngoài phạm vi repo 469/471/474 có byte lạ/GBK lẫn nên không dùng). Không thấy typo `b¶ng b¸o thö`: dòng DataID 3 giải đúng là `bảng cáo thị 1` (`b\xb6ng c\xb8o th\xde 1`); giữ nguyên cách viết nguồn.
- **Mẫu đối chiếu ≥15 template nhiều kind Prop/Box** (DataID, tên Hán, Kind, tên server1 objdata → giá trị trong `obj_names.tsv`):

| DataID | Tên Hán | Kind | Tên server1 objdata (TCVN3 giải) | `obj_names.tsv` |
|---:|---|---|---|---|
| 1 | `宝箱1` | Prop | `Bảo rương 1` | `Bảo rương 1` |
| 2 | `宝箱2` | Box | `Bảo rương 2` | `Bảo rương 2` |
| 3 | `告示牌1` | Box | `bảng cáo thị 1` | `bảng cáo thị 1` |
| 4 | `告示牌2` | Box | `bảng cáo thị 2` | `bảng cáo thị 2` |
| 5 | `告示牌3` | Box | `bảng cáo thị 3` | `bảng cáo thị 3` |
| 6 | `路标1` | Box | `dấu hiệu 1` | `dấu hiệu 1` |
| 7 | `路标2` | Box | `dấu hiệu 2` | `dấu hiệu 2` |
| 8 | `路标3` | Box | `dấu hiệu 3` | `dấu hiệu 3` |
| 39 | `传送点` | Box | `điểm đưa` | `Điểm truyền tống` (chuẩn hoá, giữ hiển thị/test cũ) |
| 272 | `大曼陀罗花` | Prop | `Đại Mạn đà la hoa` | `Đại Mạn đà la hoa` |
| 279 | `当归` | Prop | `Đương Quy` | `Đương Quy` |
| 281 | `灵芝` | Prop | `Linh Chi` | `Linh Chi` |
| 283 | `亮银矿` | Prop | `Lượng Ngân Khoáng` | `Lượng Ngân Khoáng` |
| 284 | `赤铜矿` | Prop | `Xích Đồng khoáng` | `Xích Đồng khoáng` |
| 288 | `石头` | Prop | `Đá` | `Đá` |
| 293 | `何首乌` | Prop | `Hà Thủ Ô` | `Hà Thủ Ô` |
| 294 | `路标41` | Box | `dấu hiệu 41` | `dấu hiệu 41` |
| 300 | `路标53` | Box | `dấu hiệu 53` | `dấu hiệu 53` |
| 301 | `牛皮` | Prop | `Da trâu` | `Da trâu` |
| 302 | `树杈` | Prop | `Chạc cây` | `Chạc cây` |
| 303 | `紫烟玉佩` | Prop | `Tử Yên Ngọc Bội` | `Tử Yên Ngọc Bội` |

- **Kiểm thêm `server1/lang/vn/replacename_obj.txt`**: GBK→TCVN3, header + **156 dòng dữ liệu / 150 khóa source unique** (3 tên thuốc `红药瓶`/`白药瓶`/`蓝药瓶` mỗi tên lặp 3 dòng cùng giá trị), phủ **99/99** tên Hán distinct của `ObjData.txt` repo; khác bản objdata ở **86 dòng trong 105 dòng DataID có khoá khớp** (19 dòng giống; 228 dòng ASCII không có khoá) (ví dụ `宝箱1` `Rương báu 1`, `告示牌1` `Bảng thông báo 1`, `路标1` `Biển chỉ đường 1`, `传送点` `Điểm truyền tụng`, `牛皮` `Da bò`, `石头` `Viên đá`). Chọn **objdata.txt theo DataID làm nguồn chính** (đúng yêu cầu đối chiếu DataID, giữ các mẫu `Bảo rương 1`/`Tử Yên Ngọc Bội`); ghi nhận `replacename_obj.txt` là bảng thay tên hiển thị phía client của server1 (một số bản dịch tốt hơn, một số lỗi gõ như `Điểm truyền tụng`, `RB nhiều tiền`, `Nhền nhện`) — không dùng thay thế.
- **Chuẩn hoá nhẹ đã áp (4 mục, ghi rõ)**: `传送点` → `Điểm truyền tống` (server1 objdata `điểm đưa`, replacename `Điểm truyền tụng`; giữ đúng bản dịch hiện hành của repo/test cũ); `金铠甲` `Kim KhảiGiáp` → `Kim Khải Giáp` (sửa thiếu khoảng trắng); `一点钱` `1 ìt tiền` → `Một ít tiền` (lấy replacename_obj, sửa lỗi font/dấu nguồn); `不少钱` `Không it tiền` → `Không ít tiền` (thêm dấu cho đúng chính tả nguồn). Trim khoảng trắng cuối; không bịa tên, 0 mục tự dịch.
- **Bảng phát hành**: `data/vi/obj_names.tsv` (UTF-8 không BOM, LF, TAB; 2 dòng chú thích + **99 mục** = toàn bộ 99 tên Hán distinct của `ObjData.txt` 1..333); không trùng khóa, không rỗng, bản dịch không còn Hán, không chứa `_`; 26/26 tên interactive có mục riêng (kèm 73 tên template Hán chưa có instance interactive trong 57 map hiện tại).

### 2. Cơ chế áp dụng (chỉ hiển thị, không đổi tên nội bộ)

- **Cấu trúc**: `vi_overlay.rs::ObjNames` (`load` đọc env `JX_VI_OBJ_NAMES` hoặc mặc định `<data_root>/../vi/obj_names.tsv`; `parse` bỏ comment/trống, dòng `khóa<TAB>tên`; `get`/`display` khớp toàn tên; `display_with(name, overlay)` = có mục thì dùng bản dịch bảng, không có mục thì fallback `overlay.translate(name)`, chuỗi không có cả hai khóa giữ nguyên). Nạp vào `PlayerTables.obj_names: Arc<ObjNames>` (`player.rs:270,438`), `BootReport.obj_names` (`boot.rs:84,115`) + log `vi obj names 99 entries` (`boot.rs:213`).
- **Điểm áp dụng duy nhất**: `bins/gameserver/src/listen.rs:3143-3158` (nhánh dựng dòng `obj` trong reply `npcs`), đổi `vi.translate(&o.name).replace(' ', "_")` thành `obj_names.display_with(&o.name, &vi).replace(' ', "_")`. Giữ nguyên format `obj <id> <x> <y> <template> <kind> <tên_gạch_dưới>`, id/tọa độ/template/kind/trạng thái box, `ObjInstance.name` (vẫn chữ Hán nội bộ), script/logic `obj <id>`, `Region_S.dat`, `ObjData.txt`, settings, schema.
- **Fallback & tương thích test cũ**: `未翻译名称` không có trong bảng lẫn overlay → giữ nguyên Hán; tên có khóa overlay nhưng không có trong bảng → vẫn dịch nhờ fallback; `传送点`/`紫烟玉佩` đưa vào bảng với đúng `Điểm truyền tống`/`Tử Yên Ngọc Bội`, nên `listen::tests::obj_lines_translate_names_through_overlay_and_keep_unkeyed_names` và `baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time` **vẫn xanh nguyên văn**.
- **Không sửa client**: `bins/client/src/mapobj.rs::parse_obj_line` đã tách theo khoảng trắng và đổi `_`→khoảng trắng; bản dịch trong bảng không chứa `_`, có dấu tiếng Việt nên client hiển thị đúng; test parse dòng `obj 9 ... Điểm_truyền_tống` giữ nguyên.
- **Không có đường protocol khác**: kiểm `o.name`/`obj.name` trong server — chỉ `listen.rs` dòng `obj` của `npcs` xuất tên obj; không callback Lua/thông báo mở rương nào in tên obj; không đổi gì thêm.
- **`overlay.tsv` giữ nguyên 901 mục**: không thêm mới khóa tên obj vào overlay (tránh khóa ngắn); 26 khóa cũ vẫn giữ để không đổi hành vi hội thoại/test `real_overlay_and_keys_in_repository_scripts` (count 901) và vì `obj_names` được tra trước nên dòng `obj` không còn phụ thuộc chúng.

### 3. Test & kiểm chứng

- **Unit/map**:
  - `vi_overlay::tests::obj_names_parse_falls_back_to_overlay_and_keeps_unknown_text`: parse bỏ comment/dòng hỏng/trim; `display_with` ưu tiên bảng, fallback overlay, giữ nguyên chuỗi không khóa; thiếu file rỗng.
  - `vi_overlay::tests::real_obj_names_cover_obj_data_templates_without_han`: 99 mục, LF, không trùng/rỗng/Hán/`_`, mẫu `宝箱1`→`Bảo rương 1`, `告示牌1`→`bảng cáo thị 1`, `传送点`→`Điểm truyền tống`, `紫烟玉佩`→`Tử Yên Ngọc Bội`, `石头`→`Đá`, `路标1`→`dấu hiệu 1`, `大曼陀罗花`→`Đại Mạn đà la hoa`; mọi dòng `Name` Hán trong `ObjData.txt` (105 dòng) đều có mục; đường dẫn mặc định đúng.
  - `vi_overlay::tests::loaded_world_interactive_obj_names_translate_without_han`: quét thật 57 world đã nạp, **285 instance interactive/26 tên distinct**, mọi tên có trong bảng và sau `display_with` + overlay còn **0 ký tự Hán**.
  - `main.rs::boots_the_gameserver_tree`: assert `report.obj_names.len() == 99`.
- **Giao thức**: `listen::tests::npcs_reply_localizes_interactive_obj_names_in_vietnamese_without_han` (world 25/37/53, obj thật): portal `Điểm_truyền_tống`, rương `Bảo_rương_1`, bảng `bảng_cáo_thị_1/2/3`, biển `dấu_hiệu_2`, ngọc bội `Tử_Yên_Ngọc_Bội`; đúng id/x/y/template/kind, mọi dòng `obj` trong reply không còn Hán. `listen::tests::obj_lines_translate_names_through_overlay_and_keep_unkeyed_names` giữ nguyên văn và xanh (kể cả `未翻译名称` giữ nguyên); `baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time` xanh.
- **Hồi quy**: `cargo test -q --workspace` PASS (toàn bộ unit + integration talker/npcnames/chest/protocol); `bash scripts/playtest/run.sh` PASS a–i (smoke.py không tìm obj theo tên Hán nên không bị ảnh hưởng); `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit local (chưa push).
- **Backlog còn lại**: không còn tên obj interactive nào bằng chữ Hán trong 57 world đã nạp; 0 instance-only trong định dạng `KSPObj` hiện tại; 73/99 tên Hán template chưa có instance interactive trong map hiện tại vẫn đã phủ sẵn trong bảng; `overlay.tsv` vẫn chứa 26 khóa tên obj cũ (có thể dọn ở lát sau nếu muốn tránh hoàn toàn khớp chuỗi con trong hội thoại, cần kiểm lại count 901/các khóa hội thoại); `ObjData.txt` 228 dòng tên ASCII (`Body`/`enemy…`/`potion…`) không phải chữ Hán nên không đưa vào bảng; obj client-only ở `Region_C` không được server gửi qua protocol `obj` và không parse ở client; 3 dòng server1 objdata ngoài DataID 1..333 (469/471/474) lỗi mã hóa không thuộc phạm vi repo.

## M-vi-itemnames — Việt hoá tên hiển thị vật phẩm (827 template / 783 mục)

### 1. Kiểm kê trước sửa

- **Nguồn repo**: `ItemCatalog::load` (`bins/gameserver/src/item.rs:276-582`) nạp theo thứ tự: 10 file trang bị (`meleeweapon.txt`→`rangeweapon.txt`→`armor.txt`→`ring.txt`→`amulet.txt`→`boot.txt`→`belt.txt`→`helm.txt`→`cuff.txt`→`pendant.txt`, genre 0, detail mặc định 0..9), `horse.txt` (genre 0, detail mặc định 10), `potion.txt` (genre 1), `questkey.txt` (genre 4), `TownPortal.txt` (genre 5, chỉ dòng `道具种类==5`, detail 100 = `TOWN_PORTAL_DETAIL`, particular = thứ tự dòng). Tổng **827 template**; id nội bộ là thứ tự chèn 0..826 (0..499 trang bị gốc, 500..559 ngựa, 560..584 thuốc, 585..825 questkey, 826 土地符).
- **Phân bố theo file (`template` / tên Hán distinct)**: meleeweapon 60/60, rangeweapon 30/30, armor 140/137, ring 10/10, amulet 20/20, boot 40/40, belt 20/20, helm 140/133, cuff 20/20, pendant 20/20, horse 60/30, potion 25/23, questkey 241/240, TownPortal 1/1. Tổng **827 template / 783 tên distinct**: 782 tên chứa Hán + 1 tên ASCII `BUG` (template 778, questkey detail 193); **38 tên Hán trùng** phủ 82 template (ví dụ `粗布衣` 4, `释尼帽` 4, `黄布发带` 4, `劣黄马` 2, `三花散` 2) gộp còn 783 khóa.
- **Nguồn server1 (chỉ đọc)**: `server clone/server1/settings/item/*.txt` (14 file tên tương ứng, `meleeweapon/rangeweapon/armor/ring/amulet/boot/belt/helm/cuff/pendant/horse/potion/questkey/townportal.txt`). Header các file giải GBK (một số cột tiếng Anh `ItemGenre/DetailType/ParticularType`), **các ô dữ liệu giải TCVN3 đúng 74 cặp của `vi_overlay.rs::TCVN3_TABLE`**: 0 byte lạ trong toàn bộ ô `名称` của 14 file; byte ngoài bảng chỉ xuất hiện ở ô icon `\spr\item\special\月饼.spr` (GBK) / mô tả questkey (nháy `0x93/0x94`) không dùng làm tên. Server1 có nhiều dòng hơn repo (horse 332, armor 290, questkey 1875 dòng detail 0..1874, potion 47) nên ghép theo khóa dữ liệu, không theo số dòng.

| Tiêu chí ghép | File/nhóm | Template | Khớp duy nhất | Mơ hồ | Không khớp | Tự dịch |
|---|---|---:|---:|---:|---:|---:|
| `(道具种类, 具体类别, 详细类别, 等级, 动画文件名)` | 10 file trang bị + horse | 560 | 560 | 0 | 0 | 0 |
| cùng khóa trên | potion | 25 | 23 | 0 | 2 (xử lý riêng bên dưới → vẫn dùng server1) | 0 |
| `(道具种类, 具体类别)` | questkey | 241 | 241 | 0 | 0 | 0 |
| `道具种类=5` (một dòng) | TownPortal | 1 | 1 | 0 | 0 | 0 |
| **Tổng** | 14 file | **827** | **827** | **0** | **0** | **0** |

- **Hai ca potion đặc biệt (vẫn có nguồn server1, không tự dịch)**: (1) template 576 `三花散` detail 3 level 2 — server1 thay dòng cùng khóa bằng `Đùi gà` (icon `taskobj106.spr` khác), nên lấy tên từ template 575 cùng tên Hán `三花散` ↔ `Tam Hoa Tán` (icon `obj-potion16.spr`, khớp); (2) template 577 `月饼` detail 3 level 3 — khớp server1 theo `(genre, detail, level)` + icon GBK `月饼.spr` (`Bánh Trung Thu hư`, mô tả server1 `Sử dụng vô hiệu` khớp mô tả repo “sắp hỏng/sắp biến chất”), giữ nguyên tên nguồn. Questkey dùng khóa `(genre, detail)` vì server1 đặt `详细类别=1` cho 1503 dòng (repo phần lớn 0) nhưng detail 0..240 duy nhất; 1 template `岳王剑` có icon server1 để byte GBK (`taskobj`/`岳王剑.spr` decode lỗi) nhưng tên khớp theo detail. Equipment+horse khớp cả icon, không có xung đột; **0 ca mơ hồ, 0 ca không khớp, 0 ca tự dịch**. Server1 không có bảng `itemname/replacename` riêng cho item; 2 nguồn phụ `lang/vn` không chứa tên item.
- **Chuẩn hoá nguồn (ghi rõ)**: cắt khoảng trắng đầu/cuối (hầu hết ô tên server1 có dấu cách cuối), gộp khoảng trắng đôi ở 3 tên (`梅花玉佩` `Mai Hoa  Ngọc Bội`→`Mai Hoa Ngọc Bội`, `铜钥匙` `Chìa khóa  Đồng`→`Chìa khóa Đồng`, `见性峰山洞钥匙` `Chìa khóa Kiến Tính phong sơn  động`→`Chìa khóa Kiến Tính phong sơn động`), bỏ dấu phẩy cuối ở 2 tên (`碧玺戒指` `Bích Tỷ Giới Chỉ,`→`Bích Tỷ Giới Chỉ`, `阿琼的戒指` `Nhẫn của A Kinh,`→`Nhẫn của A Kinh`); giữ nguyên chính tả nguồn `Kim Sáng Dược` (không tự sửa thành Sang) và `Bánh Trung Thu hư`; `BUG`→`BUG` theo server1. Không bịa tên/công dụng.
- **Mẫu đối chiếu ≥12 mẫu**:

| Tên Hán (repo) | Nguồn / khóa | `item_names.tsv` |
|---|---|---|
| `铁匕首` | meleeweapon, khóa+icon | `Thiết Trủy thủ` |
| `金创药（小）` | potion, khóa+icon | `Kim Sáng Dược (tiểu)` |
| `金创药（中）` | potion, khóa+icon | `Kim Sáng Dược (trung)` |
| `凝神丹（小）` | potion, khóa+icon | `Ngưng Thần đan (tiểu)` |
| `三花散` | potion, cùng tên Hán 575 | `Tam Hoa Tán` |
| `月饼` | potion, genre+detail+level | `Bánh Trung Thu hư` |
| `土地符` | TownPortal genre 5 | `Thổ địa phù` |
| `翠羽簪` | questkey genre+detail | `Thúy Vũ trâm` |
| `大曼陀罗花` | questkey genre+detail | `Đại Mạn đà la hoa` |
| `亮银矿` | questkey genre+detail | `Lượng Ngân Khoáng` |
| `岳王剑` | questkey genre+detail | `Nhạc Vương Kiếm` |
| `草鞋` | boot, khóa+icon | `Thảo Ngoa` |
| `明静袈裟` | armor, khóa+icon | `Minh Tĩnh Cà Sa` |
| `碧玺戒指` | questkey, bỏ phẩy cuối | `Bích Tỷ Giới Chỉ` |
| `BUG` | questkey detail 193 | `BUG` |

### 2. Thiết kế bảng & điểm áp dụng

- **Khóa tên Hán (không map theo template id)**: `data/vi/item_names.tsv` (UTF-8 không BOM, LF, TAB, dòng `#` chú thích nguồn/chuẩn hoá) gồm **783 mục** = 783 tên gốc distinct, phủ **827/827 template**; 773 giá trị tiếng Việt khác nhau (các tên Hán trùng có cùng bản dịch server1); không trùng khóa/rỗng/`_`/Hán; kể cả `BUG`→`BUG`. Chọn khóa theo tên Hán vì 0 xung đột giữa các template trùng tên; không cần bảng id và không đổi `ItemTemplate.name`/`ItemInstance.name` (vẫn Hán nội bộ, DB/schema/script/HaveItem/additem/find_template giữ nguyên).
- **Cấu trúc**: `vi_overlay.rs::ItemNames` (dòng 381-435) giống `NpcNames`/`ObjNames`: `load` đọc env `JX_VI_ITEM_NAMES` hoặc mặc định `<data_root>/../vi/item_names.tsv`, `parse` bỏ comment/dòng trống, cắt `\r`, trim value; `get`/`display` khớp nguyên tên, tên lạ fallback nguyên văn. Nạp `PlayerTables.item_names: Arc<ItemNames>` (`player.rs:271,440`), `BootReport.item_names` (`boot.rs:85,117`) + log `vi item names 783 entries` (`boot.rs:216`); `main.rs:167` assert 783.
- **Điểm xuất hiển thị (giữ `replace(' ', "_")` cho client `split_whitespace` + `_`→space)**:
  - `item.rs:128-143` `ItemInstance::protocol_fields(active_count, item_names)` dùng `item_names.display(&self.name).replace(' ', "_")` → mọi `bag`/`eq`/`boxitem`.
  - `item.rs:203-221` `GroundItem::protocol_line(item_names)` dùng tên Việt cho dòng `drop ... item ...`.
  - `item.rs:781-794` `ItemCatalog::shop_lines(sale_id, item_names)` dùng tên Việt cho dòng `goods`.
  - `player.rs:1003-1025` `CharacterStats::inv_lines(item_names)` (`eq`/`bag`) và `box_lines(item_names)` (`boxitem`); mọi caller trong `listen.rs` đã truyền `&world.player_tables.item_names`/`&tables.item_names` (gồm các điểm `inv`, `boxput/get`, `equip/unequip/use/dropitem/buy/sell`, `spawn_kill_drops`/`settle_poison_kills`, trap/OnDeath/timer `open_box_for_role` `listen.rs:1156-1159`).
  - `listen.rs`: `npcs` drop line `:3132`; `shop_lines` khi `Sale`/`openshop` `:1253,3654`; `open_box_for_role` `:1156`; msg server tự dựng không qua overlay được đổi sang tên Việt: drop notice `:726`, `boxput` `:3194,3201`, `boxget` `:3228,3235`, `pickup` `:3354`, `equip` `:3381,3387`, `unequip` `:3409,3415`, `use` `:3439,3475`, `dropitem` `:3539,3556`, `buy` `:3596,3604`, `sell` `:3628,3635`.
  - `lua_vm.rs:1350-1359` `item_display_name` (đã sửa thứ tự ưu tiên ở M-vi-itemnames-fix): `cb_add_item` (`:2072-2089`) ưu tiên `tables.item_names` trước (nếu có bản dịch không rỗng/không Hán thì dùng), overlay `tables.vi.translate` chỉ là fallback cho tên ngoài `item_names`; nếu kết quả vẫn còn ký tự Hán thì trả `item_names.display`. Nhờ đó msg `Bạn nhận được [...]`/`Hành trang đã đầy...` và tên trong `bag`/`inv_lines` luôn khớp nhau (ví dụ `铁匕首`→`Thiết Trủy thủ`, `草鞋`→`Thảo Ngoa`).
  - **Client không sửa logic**: `inv_ui.rs::ClientItem::parse_fields` và `shop_ui.rs::parse_goods_line` đã join các token name và đổi `_`→khoảng trắng; tên có dấu/ngoặc `()`/dấu phẩy parse đúng. Chỉ thêm test client cho tên Việt có dấu (`inv_ui.rs:1631`, `shop_ui.rs:554`).

### 3. Test & kỳ vọng cũ cập nhật

- **Unit item_names** (`vi_overlay.rs`): `item_names_parse_skips_comments_and_display_falls_back` (bỏ comment/dòng hỏng/trim, fallback tên gốc, thiếu file rỗng, đường dẫn default `vi/item_names.tsv`, 783 mục); `real_item_names_cover_item_catalog_templates_without_han` (LF, 783 khóa không trùng/rỗng/`_`/Hán, 773 giá trị distinct, 18 mẫu gồm `金创药（中）`→`Kim Sáng Dược (trung)`, `铁匕首`, `土地符`, `三花散`, `月饼`, `翠羽簪`, `明静袈裟`, `BUG`; quét `ItemCatalog` thật 827/827 template đều có mục và sau `display` còn 0 CJK).
- **Quét dữ liệu thật / protocol** (`item.rs`, `player.rs`): `display_protocol_lines_use_vietnamese_item_names_without_han` — `shop_lines` sale 37/39/65 ra đúng danh sách tên Việt không Hán (`Thiết_Trủy_thủ`…, `Kim_Sáng_Dược_(tiểu)`…, sale 65 12 thuốc), `protocol_fields` cho thuốc/vũ khí/Thổ Địa Phù, `GroundItem::protocol_line` cho đồ rơi; `inv_and_box_lines_show_vietnamese_item_names_without_han` — bag/equipped/storage mẫu (`铁匕首`, `草鞋`, `金创药（中）`) qua `inv_lines`/`box_lines` ra tên Việt, 0 CJK, còn `.name` nội bộ vẫn Hán.
- **Giao thức thật** (`listen.rs`): `item_protocol_lines_use_vietnamese_names_for_shop_bag_eq_box_ground` — mua thuốc 39/buy 561 (msg + `bag` tên `Kim_Sáng_Dược_(trung)`), `use`, mua vũ khí 37 (`bag`/msg `Thiết_Trủy_thủ`), `boxput`/`boxget` (`boxitem` + msg), `equip` (`eq 2`), `unequip`, `dropitem`, `npcs` (`drop ... item ... Thiết_Trủy_thủ`), mọi output 0 Hán. `lua_vm::tests::add_item_message_uses_vietnamese_item_name_without_han` — `AddItem(0,0,0,1)` msg `Bạn nhận được [Thiết Trủy thủ].`/túi đầy không Hán; các test `AddItem`/phần thưởng newbie và test giao thức Ba Lăng đã cập nhật kỳ vọng theo `item_names.tsv` (`Thảo Ngoa`, `Tú Ngoa`, `Bố Cân`, `Đồng Khôi`) và thêm assert `bag` khớp tên `msg` (xem M-vi-itemnames-fix).
- **Giao thức TCP/DB** (`protocol_persistence.rs`): `baling_pharmacy_talk_opens_real_potions_and_buy_puts_potion_in_bag` cập nhật kỳ vọng chặt: `goods 560` chứa `Kim_Sáng_Dược_(tiểu)`, `bag` field 17 đúng `Kim_Sáng_Dược_(trung)` + assert không Hán; `leveling_loop...` thêm `display_name` vào `CatalogTemplate` đọc `item_names.tsv`, so khớp `protocol_name()` ở `find_catalog` và ground drop (vẫn kiểm uid/detail/particular/level/stat, không nới assert).
- **Client**: `parse_fields_accepts_vietnamese_names_with_accents_and_underscores` (`Kim_Sáng_Dược_(trung)`, `Thổ_địa_phù`, `Thiết_Trủy_thủ`); `parse_goods_line_accepts_vietnamese_names_with_accents_and_underscores`; test client parser Hán cũ giữ làm hồi quy.
- **Playtest**: `scripts/playtest/smoke.py` không khớp/tìm theo tên item (chỉ dùng NPC name/level/detail/cash); `bash scripts/playtest/run.sh` PASS đủ a–i sau sửa.
- **Kỳ vọng nội bộ cố ý giữ Hán**: các assert `ItemTemplate.name`/`ItemInstance.name` (`item.rs`, `lua_vm.rs`, `listen.rs`, `store.rs`, `player.rs`) giữ nguyên vì tên nội bộ/định danh script/DB không đổi.

### 4. Backlog & giới hạn còn lại

- Định danh item nội bộ (`ItemTemplate.name`, `ItemInstance.name`, JSON DB, script `HaveItem`/`DelItem`/`AddEventItem`/`GetItemCount`) **cố ý giữ Hán** để không phá logic/test/DB; chỉ lớp hiển thị được Việt hoá.
- `overlay.tsv` còn 22 khóa tên item cũ (ví dụ `草鞋`→`Giày cỏ` vs bảng `Thảo Ngoa`, `亮银矿`→`Quặng Lượng Ngân` vs `Lượng Ngân Khoáng`) để giữ nguyên hành vi/test hội thoại M-vi-cities. **Trạng thái sau M-vi-itemnames-fix:** msg `AddItem`/`cb_add_item` đã ưu tiên `item_names.tsv` trước nên 11 khóa lệch (trong cả hai bảng) dùng đúng tên bảng (`草鞋`→`Thảo Ngoa`, `绣鞋`→`Tú Ngoa`, `布巾`→`Bố Cân`, `铜盔`→`Đồng Khôi`, `枇杷丸`→`Tỳ Bà hoàn`, `亮银矿`→`Lượng Ngân Khoáng`, `大曼陀罗花`→`Đại Mạn đà la hoa`, `树杈`→`Chạc cây`, `石头`→`Đá`, `磁铁矿`→`Từ Thiết Khoáng`, `赤铜矿`→`Xích Đồng khoáng`), khớp tên `bag`/`inv_lines`; overlay chỉ còn là fallback cho tên ngoài `item_names`. Các khóa overlay cũ còn lại (câu hội thoại/text) giữ nguyên cho test M-vi-cities xanh.
- Tên kỹ năng/chiêu thức (client `hud_ui.rs` đọc `SkillName` từ `data/client/settings/Skills.txt`), tên phái/hiệp khách hiển thị khác và `说明文字` item (không có trong protocol hiện tại) ngoài phạm vi lát này; `data/client` không đọc tên item từ settings item nên client không cần sửa.
- Item tổng hợp/đổi tên động ngoài catalog (ví dụ item test `假药`) fallback giữ nguyên tên gốc theo thiết kế; nếu sau này có item động hiển thị tên Hán cần thêm vào bảng hoặc gọi `item_names.display`.

### 5. Kiểm chứng

- `cargo test -q --workspace` PASS (client **103** test, gameserver **320** test + 17 integration test); `bash scripts/playtest/run.sh` PASS a–i; `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit. Commit local-only trên `dev`, **chưa push**.

## M-vi-itemnames-fix — ưu tiên `item_names.tsv` cho msg `AddItem` (khớp tên `bag`)

- **Lỗi thật sau verifier FAIL `ede524ba0`**: `lua_vm.rs::item_display_name` dịch overlay `tables.vi.translate(name)` trước, chỉ fallback `tables.item_names` khi còn Hán. Với 11 khóa có ở cả `overlay.tsv` và `item_names.tsv` nhưng bản dịch khác nhau (`草鞋` `Giày cỏ` vs `Thảo Ngoa`, `绣鞋` `Giày thêu` vs `Tú Ngoa`, `布巾` `Khăn vải` vs `Bố Cân`, `铜盔` `Đồng khôi` vs `Đồng Khôi`, `枇杷丸` `Tỳ Bà Hoàn` vs `Tỳ Bà hoàn`, `亮银矿`, `大曼陀罗花`, `树杈`, `石头`, `磁铁矿`, `赤铜矿`), một phản hồi TCP có thể gửi `msg Bạn nhận được [Giày cỏ].` rồi `bag 0 ... Thảo_Ngoa` — cùng vật phẩm hai tên.
- **Trước → sau**: `item_display_name` (`lua_vm.rs:1350-1359`) giờ ưu tiên `tables.item_names.get(name)` nếu bản dịch không rỗng/không Hán; chỉ dùng overlay `tables.vi.translate(name)` khi tên không có trong `item_names` (fallback); nếu vẫn còn Hán thì trả `item_names.display(name)`. Không đổi `item_names.tsv`/`overlay.tsv`/protocol/DB/schema/script/client; `cb_add_item` (`lua_vm.rs:2050-2096`) là nơi duy nhất trong `lua_vm.rs` dùng `item_display_name` cho msg `Bạn nhận được [...]`/`Hành trang đã đầy...` (đã rà các chỗ `tables.vi.translate` còn lại là hội thoại/text, không phải tên item hiển thị).
- **11 khóa lệch giờ đồng bộ theo `item_names.tsv`** cho msg `AddItem` (và khớp `bag`/`inv_lines` do `ItemInstance::protocol_fields` cũng dùng `item_names`): `草鞋`→`Thảo Ngoa`, `绣鞋`→`Tú Ngoa`, `布巾`→`Bố Cân`, `铜盔`→`Đồng Khôi`, `枇杷丸`→`Tỳ Bà hoàn`, `亮银矿`→`Lượng Ngân Khoáng`, `大曼陀罗花`→`Đại Mạn đà la hoa`, `树杈`→`Chạc cây`, `石头`→`Đá`, `磁铁矿`→`Từ Thiết Khoáng`, `赤铜矿`→`Xích Đồng khoáng`. Overlay chỉ còn là fallback cho tên ngoài `item_names`; các khóa overlay cũ còn lại (câu hội thoại/text) giữ nguyên cho test M-vi-cities xanh.
- **Test cập nhật kỳ vọng cũ (không nới assert)**: `lua_vm.rs` `add_item_dispatches_by_first_argument_type` (`Giày cỏ`→`Thảo Ngoa`, thêm assert `bag 0 ... Thảo_Ngoa`, không còn `Giày_cỏ`; túi đầy `Thảo Ngoa`); `baling_newbie_task_46_xiaoyu_grants_real_boots` (assert tên bảng `Thảo Ngoa`/`Tú Ngoa` + msg + `bag` khớp); `baling_newbie_task_48_afang_grants_real_helm_after_200_cash_purchase` (thêm assert `Bố Cân`/`Đồng Khôi` + msg + `bag` khớp); `listen.rs` `baling_main_route_dialogs_have_no_han_over_protocol` (`Giày cỏ`→`Thảo Ngoa`, `Giày thêu`→`Tú Ngoa`, `Khăn vải`→`Bố Cân`, `Đồng khôi`→`Đồng Khôi`, thêm assert dòng `bag 0` chứa token khớp msg; nhánh túi đầy `Tú Ngoa`/`Bố Cân`).
- **Test mới chứng minh msg ↔ bag thống nhất**: `lua_vm::tests::add_item_overlay_divergent_keys_match_bag_names` — 4 lần `AddItem` thật (`草鞋`/`绣鞋`/`布巾`/`铜盔`) ra đúng 4 msg `Bạn nhận được [Thảo Ngoa].`/`[Tú Ngoa].`/`[Bố Cân].`/`[Đồng Khôi].`, `bag <i>` tương ứng chứa `Thảo_Ngoa`/`Tú_Ngoa`/`Bố_Cân`/`Đồng_Khôi`, không còn `Giày_cỏ`/`Giày_thêu`/`Khăn_vải`/`Đồng_khôi`, nội bộ `ItemInstance.name` vẫn Hán. Test phân biệt được trước/sau sửa (trước sửa msg sẽ là tên overlay).
- **Kiểm chứng**: `cargo test -q --workspace` PASS; `~/harness/gates/verify.sh .` PASS ở bước riêng trước commit; commit local-only trên `dev`, **chưa push**.
