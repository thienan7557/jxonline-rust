# Công cụ quét manifest full-parity (P0-tool)

Sinh bốn CSV tái lập được vào `data/parity/` để các tier sau có nguồn đo lường chung. Python 3 stdlib, không phụ thuộc cargo.

## Chạy lại

```
export JX_SERVER1_ROOT="/Volumes/JXSERVER FULL/ALL JX/server clone/server1"
export JX_CLIENT_VLTK_ROOT="/Volumes/JXSERVER FULL/ALL JX/Client_VLTK"
python3 scripts/parity/scan.py
```

- Thiếu/sai một trong hai biến: in cảnh báo, thoát mã 2, không ghi gì.
- `--skip-external`: không cần hai biến; chỉ quét phía repo, ghi vào `data/parity/repo-only/` (không đè CSV đầy đủ; thư mục này không commit).
- `--out DIR`: đổi thư mục xuất.
- `--check-blocklist`: chỉ kiểm `git ls-files` không chứa đường dẫn bí mật (HIT = nằm dưới `data/server/`, thoát mã 1; WARN = trùng tên ở nơi khác).
- Chạy khoảng 12 giây. Đầu ra không có mốc thời gian, không có hash commit: cùng đầu vào thì CSV giống từng byte.

## Nguồn đọc

- Phía repo: git blob của `HEAD` (`git ls-tree` + `git cat-file --batch`), không đọc cây làm việc. Sửa dở của worker khác không ảnh hưởng. Muốn quét commit khác thì checkout commit đó rồi chạy lại.
- server1: chỉ `script/**/*.lua`, `settings/**`, `maps/worldset.ini`, `settings/maplist.ini` và chỉ mục `pak/maps.pak.txt`. Mọi mục khác ở thư mục gốc server1 chỉ được liệt kê (tên, số file) và gắn `secret=blocklist`; công cụ có chốt chặn từ chối mở các đường dẫn đó. Không đụng `accounts.txt`, không chạy binary.
- Client_VLTK: chỉ bảng chỉ mục của `data/*.pak` (id file) để đếm region client.
- CSV chỉ chứa đường dẫn, phân loại, hash sha256 rút gọn 16 hex, số đếm. Không chứa nội dung file.

## CSV

| File | Khoá | Cột bắt buộc, cột thêm ở cuối |
| --- | --- | --- |
| `scripts.csv` | đường dẫn dưới `script/` | `path,tier,class,detail,enc_repo,enc_server1,sha_repo,sha_server1,repo_status,decision,reason,backlog_tag,missing_api,vi` + `token_ratio,anchor` |
| `functions.csv` | tên hàm được gọi | `name,status,group,danger,policy,first_tier,files_by_tier,impl_ref,test_ref` + `confidence,files_total,files_repo,files_server1,call_sites,top_dirs` |
| `settings.csv` | đường dẫn dưới `settings/`; dòng `@root/...` và `@script/(non-lua)` là mục ngoài vùng đã phân loại | `path,class,content,refs,repo_status,decision,secret` |
| `worlds.csv` | id MapList của server1 (995 id, 324 đường dẫn map dùng chung dữ liệu) | `id,path,name_vi,type,level_hint,tier,in_repo,server_regions,client_regions,variant_of,decision,shot_ref` + `in_server1_worldset,in_repo_worldset,repo_wor,server1_pak_wor` |

### Phân loại

- `class` của script: `identical`, `same-path-different` (kèm `detail` = `text_only`/`similar` ≥0,7/`partial` ≥0,3/`rewritten` theo tỉ lệ token đã bỏ chú thích và chuỗi), `only-server1`, `only-repo`.
- `repo_status`: `test-green` (có trong `BOOT_FILES` của `boot.rs`, được test boot kiểm, hoặc là script bị test Rust trỏ tới), `untested`, `absent`.
- `decision` mặc định: identical/only-repo/test-green → `keep-repo`; same-path-different chưa test → `repo-broken-use-server1-standard`; only-server1 → `port-server1`; hook event tier 1 (`backlog_tag=tier1-side`) → `adapt` với `reason=cut-hook-event-tier1-side`; file bí mật → `excluded-secret`. Với world: `keep-repo` (id đã nạp), `share-data` (dùng chung dữ liệu với id nhỏ hơn cùng đường dẫn hoặc cùng crc `.wor`), `port-server1` (có region server và client), `no-data-defer`.
- `missing_api`: tên hàm engine chưa đăng ký mà phiên bản được chọn gọi tới (bản repo nếu `keep-repo`, bản server1 nếu port/adapt).
- `vi`: gợi ý ngôn ngữ/mã hoá chuỗi của bản server1 (`tcvn3` = chữ Việt TCVN3 cần đổi sang UTF-8, `zh` = chữ Hán gốc cần overlay vi, `mixed`, `utf8`).
- Tier: T1 world 53,96,98,25,29–36,70,71,73; T2 cấp ≤20 còn lại (kể cả Thành Đô world 11 và 剑阁西南 world 19, ép T2); T3 21–40; T4 41–60; T5 ≥61; T6 `特殊用地`/`rongyuxitong` và mọi script không neo vào map. Cấp lấy từ `NormalDropRate=npcdroprateNN.ini` của id nhỏ nhất dùng đường dẫn đó; không có thì lấy cấp nhỏ nhất của map cùng thư mục cha, không có nữa thì 10. Script tier theo map có đường dẫn dài nhất làm tiền tố, sau đó theo bao đóng `Include` từ T1 trở xuống.
- `danger`/`policy` của hàm: `gm` → `jx-dev-only`; `real_money_account` (ExtPoint...) → `local-fake+jx-dev-only`; `code_exec` → `script-dir-sandbox`; `filesystem_os`: `execute`/`exit`/`openfile`/`closefile`/`write`/`read`/`rename` → `exclude`, `File_Create`/`IniFile_*` → `data-dir-sandbox`, `WriteGoldLog` → `log-local`; `interserver_relay` (kể cả tiền tố `LG_ LGM_ TONG_ TONGM_ Ladder_ BT_`) → `single-server-stub`.
- Thẻ `backlog_tag` (phân tách bằng `;`): `chengdu-jiange-t2` (neo dưới `西南北区/成都`, `西南北区/剑阁西南`), `task47-obj` (T1 gọi `GetTask(47)`/`SetTask(47`: cặp NPC 古老太/游客 của nhiệm vụ vật phẩm 183), `wine-timer` (T1/T2, đường dẫn có `酒`), `songjin-pk` (đường dẫn có `宋金`/`songjin`), `tier1-side` (hook event, xem dưới).

## Điểm còn là heuristic (cổng duyệt cần biết)

- Hàm engine thiếu (`status=engine_missing`): trích bằng regex trên mã đã bỏ chú thích/chuỗi. `confidence=high` là tên bắt đầu bằng chữ hoa và chỉ gồm chữ/số; `medium`/`low` có thể là hàm do script tự định nghĩa theo cách động, tên cục bộ, hoặc hàm Lua 4 thiếu. Không coi `medium/low` là API engine thật khi chưa đọc mã gọi.
- `group` và `danger` phân nhóm theo tên (regex và danh sách tay). `group=other` và hàm không có `danger` chưa được xét an toàn.
- `refs` của settings: tìm chuỗi `settings\...` trong Rust, Lua repo, Lua server1 và chính các file settings; không bắt được đường dẫn ghép động. `refs` rỗng không có nghĩa chắc chắn không dùng. `secret=review` là trùng từ khoá (mật khẩu, IP, token...) trong nội dung, chỉ để soát tay.
- `tier1-side`: file T1 nằm dưới `event/ vng_event/ activitysys/ sukien_nam/` hoặc có `Include` trỏ vào các thư mục đó. Chỉ `only-server1` mới đổi decision sang `adapt`.
- `test_ref`: chỉ hàm đã đăng ký; là các file Rust ở `bins/gameserver` có từ đó trong khối test (khớp từ khoá, không chứng minh test chạy hàm).
- Tier của map: sửa lỗi của prototype planner. Prototype đọc `levels.txt` bằng regex nuốt mất đường dẫn với map không có kiểu (`Cave`, `Tong`...), nên 52 map hầm/mê cung tụt về cấp thư mục cha (T2/T3). Bản trong repo dùng đúng cấp (ví dụ 药王洞二层 = 70 → T5). Ngoài ra Thành Đô và 剑阁西南 (T1 trong prototype) nay là T2 theo quyết định đã chốt.
- Sai khác `functions.csv` so với prototype: 5292 tên thay vì 5297 và `engine_missing` 1121 thay vì 1122, vì công cụ không mở `npcinfo.lua` và `worldrank/` (nằm trong blocklist).
- `shot_ref` của world để trống: chờ gắn ảnh chụp ở tier sau.

## Kiểm blocklist

Lệnh: `python3 scripts/parity/scan.py --check-blocklist`. Kết quả tại thời điểm tạo: 38418 file được git theo dõi, HIT = 0 (không file nào dưới `data/server/` khớp danh sách). WARN = 1: `data/client/settings/ServerList.ini`, file danh sách máy chủ của client gốc được trích từ trước (commit `7183c4e8`), cùng tên nhưng không phải tệp server1 và không được tạo bởi công cụ; để nguyên, chỉ báo.

Danh sách chặn: `Serverlist.ini`, `goc_serverlist.ini`, `serverlist*`, `servercfg.ini`, `servercf0.ini`, `sysalarmconfig.ini`, `package.ini`, `antibotconfig.ini`, `rolenamechangehis.ini`, `worldrank/`, `Logs/`, `*.so`, `accounts*`, và mọi file ở thư mục gốc server1 ngoài `script/ settings/ maps/`.
