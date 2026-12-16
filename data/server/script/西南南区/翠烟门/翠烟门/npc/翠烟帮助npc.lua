-- 翠烟帮助NPC
-- By: Dan_Deng(2003-11-21)

Include("\\script\\global\\map_helper.lua")
-- T2-sects: cắt Include dragonfive (hệ giáo dục tân thủ chưa cài); bỏ option Long Ngũ/skill_help
npc_name = "Ngạo Mai"
	
function main(sel)
	UTask_cy = GetTask(6)
	player_faction = GetFaction()
	if (player_faction == "翠烟门") then		-- 本门弟子
		RestoreLife()		-- 本门免费治疗
		RestoreMana()
		RestoreStamina()
		Say(" Ta vừa ra đời đã bị vứt bỏ, may nhờ Chưởng môn cứu giúp. 18 năm nay lớn lên tại đây, từng ngọn cây cọng cỏ đều quen thuộc.",5,"Tìm hiểu điển cố bổn môn/faction","Tìm hiểu các vị tỷ muội/member","Tìm hiểu nhiệm vụ /task_get","Tìm hiểu sở trường luyện công/map_help","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 70*256) then				-- 本门出师
		if (UTask_cy == 80*256) and (GetTask(1) == 70*256) and (HaveMagic(93) == -1) then		-- 修正翠烟重返门派后的一个BUG，技能标记为未学“慈航普渡”
			Talk(1,""," Tâm trạng của tỷ có chút hỗn loạn, đừng lo lắng nữa, bây giờ đã tốt rồi!")
		else
			Say(" Sư tỷ khó thể trở về, lần này đến thăm tỷ muội ta có chuyện gì không?",5,"Ôn lại chuyện năm xưa bổn môn/faction","Ôn lại các tỷ muội năm xưa/member","Ta còn có thể giúp gì không/task_get","Tìm hiểu sở trường luyện công/map_help","Không hỏi nữa!/nothing")
		end
	elseif (player_faction ~= "") then			-- 非本门出师、其它门派（门派不为空即指非新手）
		Say(" Xin hỏi ngươi đến Thúy Yên môn để thăm thân hay thăm bạn? Có gì không biết cứ hỏi Tiểu muội.",3,"Tìm hiểu quý phái/faction","Tìm hiểu các tỷ muội Thúy Yên/member","Không hỏi nữa!/nothing")
	else													-- 新手
		Say(" Tỷ đến thăm viếng hay là bái sư? Có gì không hiểu cứ hỏi muội.",4,"Tìm hiểu quý phái/faction","Tìm hiểu các tỷ muội Thúy Yên/member","Tìm hiểu điều kiện nhập môn/task_get","Không hỏi nữa!/nothing")
	end
end

----------------- 门派介绍部份 ----------------------------
function faction()
	Say(" Thế Tỷ muốn muội giới thiệu gì về bổn môn?",5,"Khởi nguyên môn phái/F1","Vị trí địa lý /F2","Địa vị giang hồ /F3","Đặc sắc môn phái/F4","Không hỏi nữa!/nothing")
end

function F1()
	Say(" Tổ sư sáng lập môn phái do bị đàn ông phụ bạc, nên ẩn cư ở biên giới Vân Nam, một hôm trên đường đi gặp mấy cô gái cũng bị hất hủi ruồng bỏ, nhớ đến ngày xưa, sinh lòng trắc ẩn nên mang về nuôi dưỡng và truyền dạy võ công. Thuý Yên của chúng ta cũng từ đó mà được sáng lập.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F2()
	Say(" Nơi đây nằm bên bờ Nhĩ Hải Thương Sơn Đại Lý phong cảnh hữu tình.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F3()
	Say(" Bổn phái và Đường Môn được gọi là 'Võ Lâm Nhị Môn', dựa vào sự thần bí mà danh động giang hồ, là giấc mộng vừa đẹp vừa mơ hồ của các trang nam tử. Đối với người ngoài mà nói thì không ai có thể nói rõ môn phái Thuý Yên môn chúng ta là thiên đường hay địa ngục.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F4()
	Say(" Do đệ tử của bổn phái ai cũng là những tuyệt sắc giai nhân, nên khiến cho các nam tử đều rung động ngay cả trong mơ vẫn còn thèm muốn. Cho nên sư tổ sáng lập môn phái đã đưa ra một quy tắc. Vì để tránh cho các đệ tử của Thuý yên môn không bị đàn ông lừa gạt và ruồng bỏ, phàm là nam tử muốn vào Thuý Yên môn thì phải có võ công tuyệt thế và phải giao ra một vật quý hiếm, đồng thời đời đời không được rời khỏi Thuý Yên Môn.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 成员介绍部份 ----------------------------
function member()
	Say(" Thế Tỷ muốn tìm hiểu về vị tỷ muội nào?",11,"Chưởng môn Doãn Hàm Yên/Myun","Hải Đường Sứ Giả Lệ Thu Thủy/Mli","ThủyTiên Sứ Giả Yên Hiểu Trái/Myan","Tường Vi Sứ Giả Hà Mộ Tuyết /Mhe","Lê Hoa Sứ Giả Chung Linh Tú /Mzhong","Xuân Hương bà bà /Mchun","Nhược Lan/Mruo","Phong Trúc/Mfeng","Tiếu Cúc/Mxiao","Ngạo Mai/Mao","Không hỏi nữa!/nothing")
end

function Myun()
	Say("Chưởng môn Doãn Hàm Yên   Vị trí: Thúy Yên lầu   Tọa độ: 35,75<enter> Doãn Chưởng môn lớn lên tại Thuý Yên môn, sau này quen biết với Đường môn Đường Nhất Trần, trải qua nhiều gian khổ cuối cùng sống được với nhau. Hiện tại Thuý Yên Đường môn được người đời ca thưởng.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")

end

function Mli()
	Say("Hải Đường Sứ Giả Lệ Thu Thủy<enter> Lệ sư tỷ tính cách cao ngạo, rất ghét đàn ông, nên một mực phản đối chưởng môn kết thân cùng với Đường Nhất Trần.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Myan()
	Say("Thủy Tiên Sứ giả Yên Hiểu Trái, Vị trí: Thủ Ngọc Sảnh, Toạ độ: 43, 90<enter>từ khi Yên sư tỉ còn nhỏ mẫu thân bị phụ thân ruồng bỏ, cộng thêm bị bệnh hiểm nghèo, bị người ta lăng nhục mà chết, tạo ra một vết thương sâu đậm trong lòng tỷ ấy. Cho nên tuy bề ngoài yểu điệu, nhưng nội tâm rất kiên cường. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mhe()
	Say("Tường Vi Sứ Giả Hà Mộ Tuyết. Vị trí tại sảnh Bách Hoa. Tọa độ: 52, 85<enter> Hà tỷ tỷ dịu dàng linh hoạt, tất cả các tỷ muội chúng ta ai cũng đều thích tỷ ấy, nhưng tên Dương Hồ ở Thiên Vương bang vì thù nhà nợ nước gì đó mà không ngó ngàng đến Hà tỷ tỷ. Thật đáng thương. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mzhong()
	Say("Lê Hoa Sứ Giả Chung Linh Tú<enter>Chung muội muội nhỏ tuổi nhất, nhưng là người có tiền đồ nhất. Do cha mẹ của muội ấy bị giặc Kim sát hại, người thân bị lưu lạc cho nên rất căm thù giặc Kim, chuyên tâm luyện tập võ thuật để đợi ngày báo thù cho cha mẹ.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mchun()
	Say("Xuân Hương bà bà   Vị trí: Hậu hoa viện   Tọa độ: 40,74<enter> Xuân Hương bà bà là a hoàn của chưởng môn lập phái, bà ta đối xử với chúng ta vô cùng nhã nhặn và thân thiết.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mruo()
	Say("Nhược Lan  Vị trí: Quãng trường   Tọa độ: 48,84  Phụ trách: Giao dịch binh khí ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mfeng()
	Say("Phong Trúc   Vị trí: Quãng trường   Tọa độ: 51,85   Phụ trách: Giao dịch trang bị ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mxiao()
	Say("Tiếu Đào   Vị trí: Quãng trường   Tọa độ: 53,86   Phụ trách: Giao dịch dược phẩm",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mao()
	Say("Ngạo Mai    đây chính là ta! ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 任务介绍部份 ----------------------------
function task_get()
	UTask_cy = GetTask(6)
	if (UTask_cy < 10*256) then	-- 未入门
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Đại Mạn Đà La hoa, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_enroll","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 10*256) and (UTask_cy < 20*256) then
		Say(" Nhiệm vụ của ngươi hiện giờ là nhiệm vụ Thúy Vũ Trâm, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L10","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 20*256) and (UTask_cy < 30*256) then
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Đại Mạn Đà La hoa, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L20","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 30*256) and (UTask_cy < 40*256) then
		Say(" Nhiệm vụ hiện giờ của ngươi là Vũ ý Nghê Thường. Hiện đã "..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L30","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 40*256) and (UTask_cy < 50*256) then
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Diệt ác Bá Điểm Thương Sơn, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L40","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 50*256) and (UTask_cy < 60*256) then
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Bắt trộm Thiên Tầm Tháp, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L50","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 60*256) and (UTask_cy < 70*256) then
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Bí mật Mê cung cấm địa, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L60","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_cy >= 70*256) and (UTask_cy < 80*256) then
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Trùng phản sư môn, hiện đã"..UTask_cy..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_return","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	else
		Say(" Ngươi bây giờ có thể tự do ra vào môn phái, tạm thời không có nhiệm vụ mới, hiện đã"..UTask_cy..".",3,"Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	end
end

function T_all()
	Say(" Thế Tỷ muốn tìm hiểu nhiệm vụ nào?",10,"Nhiệm vụ nhập môn/T_enroll","Nhiệm vụ Thúy Vũ trâm/T_L10","Nhiệm vụ Đại Mạn Đà La hoa/T_L20","Nhiệm vụ Vũ Y Nghê Thường/T_L30","Nhiệm vụ Điểm Thương sơn diệt trừ ác Bá /T_L40","Nhiệm vụ bắt cướp ở Thiên Tầm Tháp/T_L50","Nhiệm vụ mê cung cấm địa/T_L60","Nhiệm vụ trùng phản sư môn/T_return","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function T_enroll()
	Talk(1,"t_all","Muốn nhập môn học võ, chỉ cần thuộc tính hệ Thủy, chưa nhập phái khác và đẳng cấp trên 10, đến bất kỳ Tân Thủ Thôn đối thoại với Hoa sứ của bổn môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư.")
end

function T_L10()
	Talk(4,"t_all","Sau khi nhập môn, đồng thời đẳng cấp đạt trên cấp 10, bạn có thể tiếp nhận nhiệm vụ Thúy Vũ Trâm. Vượt qua nhiệm vụ này bạn được thăng làm Tam Phẩm Hoa Sứ, học được <color=blue>Thúy Yên Đao pháp và Thúy Yên song đao<color>. ","Bước 1: Tại <color=blue>lầu Thúy Yên<color> tìm gặp <color=blue>chưởng môn Doãn Hàm Yên<color> Tiếp nhận nhiệm vụ đến <color=blue>cánh rừng phía đông nam<color> tìm cây <color=red> Thúy Vũ trâm<color> bị mất. ","Bước 2: Trong khu rừng phía đông nam đánh bại <color=blue>Hỏa hồ<color> nhặt về cây <color=red> Thúy Vũ trâm<color> ","Bước 3: Về đến <color=blue>lầu Thúy Yên<color> phục mệnh với chưởng môn <color=blue>Doãn Hàm Yên<color>, giao <color=red> Thúy Vũ trâm<color> nhiệm vụ hoàn thành ")
end

function T_L20()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm vụ Thúy Yên trâm và đẳng cấp trên 20, bạn có thể nhận nhiệm vụ Đại Man Đà La Hoa. Vượt qua nhiệm vụ này bạn sẽ được phong là: <color=blue>Nhị Phẩm Hoa Sứ<color>, học được <color=red>Băng Tâm Trái ảnh<color> ","Bước 1: Trong <color=blue>Thủ Ngọc sảnh<color>, gặp <color=blue>Yên Hiểu Trái<color> nhận nhiệm vụ đi đến <color=blue>vách núi phía tây bắc<color> hái <color=red>10 bông hoa Đại Man Đà La<color> ","Bước 2: Khi hái hoa Man Đà La ở vách núi tây bắc thì cần phải cẩn thận <color=blue>trước khi độc tính phát tán<color> phải quay về <color=blue>Thủ Ngọc sảnh<color> giải độc nếu không chất độc sẽ phát tán toàn thân ","Bước 3: Hái được 10 đóa Đại Mạn Đà La hoa, về Thủ Ngọc sảnh phục mệnh, hoàn thành nhiệm vụ.")
end

function T_L30()
	Talk(7,"t_all","Sau khi hoàn thành nhiệm vụ Đại Man Đà La Hoa và đẳng cấp đạt trên 30, bạn có thể tiếp nhận nhiệm vụ Vũ Y Nghê Thường. Vượt qua nhiệm vụ này bạn sẽ được phong là: Nhất Phẩm Hoa Sứ và sẽ được học <color=blue>Vũ Đả Lê Hoa, Phù Vân Tản Tuyết<color>. ","Bước 1: Tại <color=blue>điện Bách Hoa<color>, gặp <color=blue>Hà Mộ Tuyết<color> nhận nhiệm vụ đi đến <color=blue>Đoàn lão nông<color> trong <color=blue> thành Đại Lý<color> tìm hỏi bí quyết trồng <color=blue> Vũ Y Nghê Thường<color> ","Bước 2: Đến thành Đại Lý tìm đến Đoàn lão nông phát hiện ông ấy đau buồn vì đứa cháu gái bị bọn thổ phỉ trên <color=blue>Điểm Thương Sơn<color> bắt đi, bèn đi cứu <color=blue>cháu gái <color> ông ấy trước. ","Bước 3: Đến <color=blue>động thổ phỉ ở Điểm Thương sơn<color>, đánh bại <color=blue>tên thủ lĩnh thổ phỉ<color>, cứu thoát đứa cháu của Đoàn lão nông. ","Bước 4: Được biết cách trồng Vũ Y Nghê Thường cần phải có <color=blue>cá Ngân Tuyết<color> sống trong <color=blue>Nhĩ Hải<color>, <color=red>Bích Thường Phượng Điệp<color> sống cạnh <color=blue>Hồ điệp Tuyền<color>, và <color=red>con giun đất đỏ<color> ở gần <color=blue>Vân Nông đình<color>. ","Bước 5: Đến Nhĩ Hải tìm <color=blue>thuyền gia<color> mua <color=red>cá Ngân Tuyết<color>, đến bờ Hồ Điệp Tuyền lấy được Bích Thường Phượng Điệp, và đào lấy giun đất đỏ gần Nông Vân đình ","Bước 6: Về đến <color=blue>Bách Hoa Điện<color> lấy bí quyết trồng cấy Vũ Y Nghê Thường, nói với <color=blue>Hà Mộ Tuyết<color>, đồng thời lấy cá Ngân Tuyết, Bích Thường Phượng Điệp và giun đất đỏ giao cho cô ấy, nhiệm vụ hoàn thành. ")
end

function T_L40()
	Talk(5,"t_all","Hoàn thành nhiệm vụ đồng thời đẳng cấp đạt 40, bạn có thể nhận nhiệm vụ trừ ác bá Điểm Thương Sơn. Vượt qua nhiệm vụ này bạn sẽ trở thành Hoa Tiên sứ giả, được học <color=blue>Hàn Băng Hộ Thân<color> ","Bước 1: Gặp <color=blue>Yên Hiểu Trái<color> ở <color=blue>Thiên Điện<color>, nhận nhiệm vụ diệt trừ <color=blue>ác bá<color> cưỡng đoạt thiếu nữ khét tiếng trong <color=blue>thành Đại Lý<color> ","Bước 2: Đến thành Đại Lý, tìm <color=blue>tên ác bá<color>, phát hiện ra một <color=blue>lối đi bí mật xuống lòng đất<color> ở góc vườn. Đi vào mật đạo đánh bại <color=blue>trợ thủ của hắn<color>, giải cứu những thiếu nữ trong mật đạo, đồng thời biết tên ác bá đã bắt vài cô khác lên <color=blue>Điểm Thương Sơn <color> rồi. ","Bước 3: Đến <color=blue>Điểm Thương sơn động<color>, đánh bại <color=blue>trợ thủ, hộ viện, bảo tiêu của tên ác bá<color>, lấy đuợc <color=red>3 chìa khóa mở cửa<color>, cứu được những <color=blue> thiếu nữ<color> bị nhốt trong phòng tối. ","Bước 4: Về đến <color=blue>Thiên Điện Nga Mi<color>, gặp Yên Hiểu Trái phục mệnh, nhiệm vụ hoàn thành. ")
end

function T_L50()
	Talk(5,"t_all","Sau khi hoàn thành nhiệm vụ Điểm Thương sơn diệt ác bá và đẳng cấp đạt trên 50, bạn có thể nhận nhiệm vụ Thiên Tầm Tháp. Vượt qua nhiệm vụ này bạn sẽ trở thành Hoa Tinh, học được <color=blue>Tuyết ảnh <color> ","Bước 1: Gặp <color=blue>chưởng môn Doãn Hàm Yên<color> ở <color=blue>Thúy Yên Lầu<color>, tiếp nhận nhiệm vụ, trợ giúp Sùng Thánh tự bắt <color=blue> đạo tặc<color> đã lấy trộm <color=red>Vũ Đồng Quan Âm<color> ","Bước 2: Đến <color=blue>Sùng Thánh tự<color> đối thọai <color=blue>Hư Viên phương trượng<color>, được biết bọn cướp đã chạy vào trong <color=blue>Thiên Tầm Tháp<color>. ","Bước 3: Đi vào Thiên Tầm Tháp, mỗi tầng lầu đều bánh bại bọn đạo tặc, đoạt lại <color=red>Vũ Đồng Quan Âm<color>. ","Bước 4: Về đến <color=blue>Thúy Yên lầu<color>, gặp Doãn Hàm Yên phục mệnh, nhiệm vụ hoàn thành. ")
end

function T_L60()
	Talk(6,"t_all","Sau khi hoàn thành nhiệm vụ Thiên Tầm Tháp và đẳng cấp đạt đến 50, ngươi có thể tiếp nhận nhiệm vụ Cấm địa mê cung. Hoàn thành nhiệm vụ này, ngươi đuợc phong làm Hoa Tiên, thuận lợi xuất sư.","Bước 1: Gặp <color=blue>Xuân Hương bà bà<color> ở <color=blue>Hậu Hoa Viên<color>, tiếp nhận nhiệm vụ, đến <color=blue>Cấm Địa<color> tìm ra sự thật về lời truyền môn quy. ","Bước 2: Đầu tiên ở <color=blue>cấm địa mê cung<color> tìm được một chiếc <color=red>khăn lụa<color>, sau đó vào đến vùng cấm địa cuối cùng là <color=blue>Đoạn Trường Cốc<color> ","Bước 3: đối thoại với một <color=blue>ông lão vô danh<color> trong Đoạn Trường Cốc, nghe ông ấy nói về những chuyện của vị sư tổ lập phái, và có được <color=red>bức thư<color> ghi chép mọi việc ","Bước 4: Sau khi trở lại <color=blue>Hậu Hoa Viên<color>, nói cho Xuân Hương bà bà nghe những điều mình đã tìm ra. ","Bước 5: Đến lầu <color=blue>Thúy Yên<color> mang <color=red>thư<color> giao cho <color=blue>chưởng môn<color>, nhiệm vụ hoàn thành ")
end

function T_return()
	Talk(3,"t_all","Sau khi thành tài xuống núi, đồng thời đẳng cấp đã đạt trên 60, bạn có thể trùng phản sư môn. Sẽ được thăng làm Hoa Thần, học được tuyệt học trấn phái <color=blue>Mục Dã Lưu Tinh, Bích Hải Triều Sinh, và Băng Cốt Tuyết Tâm <color> ","Bước 1: Sau khi đạt đẳng cấp quá cấp 60, gặp <color=blue>Doãn Hàm Yên<color> tại <color=blue> Phòng chính<color>, cầu xin bà cho quay về Thúy Yên ","Bước 2: Giao nạp <color=red>50000 lượng bạc<color>, trở về Thúy Yên môn ")
end

----------------- 结束 ---------------------------
function nothing()
end
