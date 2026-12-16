--峨嵋派帮助NPC
-- By: Dan_Deng(2003-11-25)

Include("\\script\\global\\map_helper.lua")
npc_name = "Khởi Ông"

function main(sel)
	UTask_gb = GetTask(8)
	player_faction = GetFaction()
	if (player_faction == "丐帮") then		-- 本门弟子
		RestoreLife()		-- 本门免费治疗
		RestoreMana()
		RestoreStamina()
		Say("Ta theo Cái bang đã 50 mấy năm rồi, nếu tính ra thì cũng là sư thúc của Hà Bang Chủ. Có vấn đề gì không hiểu thì cứ hỏi ta là được rồi.",5,"Tìm hiểu việc của bổn bang/faction","Tìm hiểu các vị trong bổn bang/member","Tìm hiểu nhiệm vụ /task_get","Tìm hiểu sở trường luyện công/map_help","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 70*256) then				-- 本门出师
		Say("Ngươi xuất sư đã mấy năm, chẳng lẽ vẫn còn nhớ được những sự gian khổ lúc đó ư? Khà! Khà! Khà!",5,"Ôn lại bổn môn cố sự /faction","Thăm lại huynh đệ đồng môn/member","Ta còn có thể giúp gì không/task_get","Tìm hiểu sở trường luyện công/map_help","Không hỏi nữa!/nothing")
	elseif (player_faction ~= "") then			-- 非本门出师、其它门派（门派不为空即指非新手）
		Say("Hoan nghênh đến Cái Bang! Không biết có gì chỉ giáo?",3,"Tìm hiểu quý bang/faction","Tìm hiểu các vị anh hùng/member","Không hỏi nữa!/nothing")
	else													-- 新手
		Say("Cái Bang luôn hoan nghênh các vị đồng đạo có cùng chí hướng chống Kim!",4,"Tìm hiểu quý bang/faction","Tìm hiểu các vị anh hùng/member","Tìm hiểu điều kiện nhập môn/task_get","Không hỏi nữa!/nothing")
	end
end

----------------- 门派介绍部份 ----------------------------
function faction()
	Say("Vậy thì ngươi muốn nghe ta giới thiệu về bộ phận nào của bổn bang? ",5,"Khởi nguyên Cái bang/F1","Vị trí địa lý /F2","Địa vị giang hồ /F3","Đặc sắc môn phái/F4","Không hỏi nữa!/nothing")
end

function F1()
	Say("Lịch sử của bổn bang đã có từ lâu. Từ lúc sơ Tống đã có danh xưng 'Thiên hạ đệ nhất bang' rồi. Danh chấn giang hồ, anh tài của bổn bang như 'Ngọa hổ tàng long', thời nào cũng có!",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F2()
	Say("Suốt Đông Tây Nam Bắc, nơi nào có ăn mày, nơi đó có Cái bang!",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F3()
	Say("Cái Bang xưng là 'Thiên hạ đệ nhất bang', đã gặp không ít phiền phức với giới võ lâm Trung Nguyên. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F4()
	Say("Nét đặc sắc nhất của Cái Bang là: xin ăn để sống, xem như là gia tài quý nhất vậy. Gia nhập Cái bang phải từ bỏ hết gia sản, ăn xin mà sống. Bởi vì sự phân bố của bổn bang rất rộng, cho nên tai mắt cũng nhiều, tin tức cực kỳ mau lẹ ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 成员介绍部份 ----------------------------
function member()
	Say("Muốn nghe ta giới thiệu vị nào trong bổn bang?",11,"Bang chủ Hà Nhân Ngã /Mhe","Chấp pháp trưởng lão Mạnh Thương Lương/Mmeng","Chưởng bổng trưởng lão La Khuông Sinh/Mluo","Truyền công trưởng lão Ngụy Liễu Ông/Mwei","Chưởng Bát trưởng lão Xà Tam Trượng/Mshe","Triệu đà chủ /Mzhao","Mạnh Viễn Tài/Myuan","Trương Tán/Mzhang","Lý Tý /Mli","Vương Ngô /Mwang","Không hỏi nữa!/nothing")
end

function Mhe()
	Say("Bang chủ Hà Nhân Ngã   Vị trí: Cái Bang Quảng trường   Tọa độ: 191,231<enter>hào hiệp trượng nghĩa, khí khái hơn người. Rất xem trọng nghĩa khí, thích uống rượu. Mặc dù thường uống đến say túy lúy nhưng xử lý những sự việc của bổn bang thì lại vô cùng sáng suốt",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mmeng()
	Say("Chấp pháp trưởng lão Mạnh Thương Lương   Vị trí: Cái Bang Quảng trường   Tọa độ: 194,236<enter>Công chính nghiêm minh, chấp pháp như sơn. Có lúc xử lý giống như không có tình người. Với huynh đệ trong bang không còn tình cảm sâu đậm. Ông ta vô cùng yêu quý Mạnh Viễn tài",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mluo()
	Say("Chưởng Bổng trưởng lão La Khuông Sinh   Vị trí: Cái Bang Quảng trường   Tọa độ: 190,226<enter>Là người trung hậu, trầm lặng ít nói. Một lời nói ra chắc như đinh đóng cột. Rất ít khi xuất hiện trong bổn bang.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mwei()
	Say("Truyền công trưởng lão Ngụy Liễu Ông   Vị trí: Cái Bang Quảng trường   Tọa độ: 191,241<enter> tính tình nóng nảy, có thù không tha.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mshe()
	Say("Chưởng Bát trưởng lão Xà Tam Trượng   Vị trí: Cái Bang Quảng trường   Tọa độ: 189,236<enter> là một người bình dị dễ gần, thường thích nói chuyện tiếu lâm với mọi người. Là một trong những bang chủ được đệ tử của Cái bang yêu thích.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mzhao()
	Say("Triệu Đà chủ   Vị trí: Dương Châu Tứ Vọng đình Bắc   Tọa độ: 213,177<enter> Dương Châu là đà chủ phân đà thứ 3 ở Dương Châu, tính tình cẩn thận! Nghiêm minh chính trực.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Myuan()
	Say("Mạnh Viễn Tài   Vị trí: Khu rừng ngoài Cái Bang <enter> là đệ tử 5 túi. Là cháu của Chấp pháp trưởng lão Mạnh Thương Lương. Là người tham lam háo danh, đã từng bị các vị trưởng lão giáo huấn. Nhưng hắn là người rất thông minh, nói chuyện rất có hứng thú.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mzhang()
	Say("Trương Tản   Vị trí: Quảng trường   Tọa độ: 48,84   Phụ trách: Giao dịch binh khí ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mli()
	Say("Lý Tý   Vị trí: Quảng trường   Tọa độ: 51,85   Phụ trách: Giao dịch trang bị ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mwang()
	Say("Vương Ngô   Vị trí: Quảng trường   Tọa độ: 53,86   Phụ trách: Giao dịch Dược phẩm",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 任务介绍部份 ----------------------------
function task_get()
	UTask_gb = GetTask(8)
	if (UTask_gb < 10*256) then	-- 未入门
		Say("ngươi hiện tại chưa nhập môn, nếu muốn nhập môn, chỉ cần tìm được đệ tử tiếp dẫn bổn môn ở bất kì thôn mới nào là được, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_enroll","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 10*256) and (UTask_gb < 20*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ mua rượu, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L10","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 20*256) and (UTask_gb < 30*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ giáo huấn Mạnh Viễn Tài, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L20","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 30*256) and (UTask_gb < 40*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ Náo Quỷ Phong Ba, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L30","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 40*256) and (UTask_gb < 50*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ bảo vệ Trương Tuấn, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L40","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 50*256) and (UTask_gb < 60*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ Trung Nguyên Địa Hình Đồ, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L50","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 60*256) and (UTask_gb < 70*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ Xuất sư, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L60","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_gb >= 70*256) and (UTask_gb < 80*256) then
		Say("Nhiệm vụ hiện giờ của ngươi là nhiệm vụ Trùng phản sư môn, đã được ghi nhớ "..UTask_gb..".",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_return","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	else
		Say("Bây giờ ngươi có thể tự do hành tẩu giang hồ, tạm thời chưa có nhiệm vụ mới, đã được ghi nhớ "..UTask_gb..".",3,"Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	end
end

function T_all()
	Say("Muốn tìm hiểu nhiệm vụ gì?",10,"Nhiệm vụ nhập môn/T_enroll","Nhiệm vụ mua rượu/T_L10","Nhiệm vụ giáo huấn Mạnh Viễn Tài/T_L20","Nhiệm vụ náo quỷ phong ba/T_L30","Nhiệm vụ bảo hộ Trương Tuấn/T_L40","Nhiệm vụ Trung nguyên địa đồ/T_L50","Nhiệm vụ xuất sư /T_L60","Nhiệm vụ trùng phản sư môn/T_return","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function T_enroll()
	Talk(1,"t_all","Muốn nhập môn học nghệ, chỉ thuộc hệ Hỏa, chưa gia nhập phái khác đồng thời đẳng cấp trên 10, đến bất kỳ Tân Thủ Thôn nào đối thoại với Đệ tử bổn phái.Trước tiên phải hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư!")
end

function T_L10()
	Talk(5,"t_all","Sau khi nhập môn và đẳng cấp của ngươi đã lên đến cấp 10. ngươi có thể tiếp nhận nhiệm vụ đi Giao dịch rượu. Thông qua việc hoàn thành nhiệm vụ này, ngươi sẽ được thăng là: Chấp đại đệ tử, được học võ công<color=blue> Cái Bang Bổng Pháp, Cái bang quyền pháp<color>. ","Bước thứ nhất: Đến chỗ của<color=blue> Bang chủ Hà Nhân Ngã<color> Tiếp nhận nhiệm vụ. Đi mua 5 loại rượu nổi tiếng: Trung Tuyền < color=red>, Kim Lăng Xuân, Bách hoa nương, Kinh Hoa Lộ, Song Câu Đại Khúc. <color>. ","Bước thứ hai: Gặp<color=blue> Dương Châu tửu lầu <color> mua được 4 loại rượu, <color> nhưng <color=red>còn Trung Tuyền tửu<color> thì đã bị Túy Bán Tiên< color>đến mua trước rồi ","Bước thứ ba: Tìm<color=blue> được Túy Bán Tiên <color>bên cạnh tửu lầu <color=blue>. Đáp ứng được những yêu cầu của hắn, <color=blue>nhận được Trung Tuyền Tửu ","Bước thứ tư: Trở về <color=blue> Cái bang <color>, gặp<color=blue>Hà Nhân Ngã<color>Giao năm loại rượu<color=red>cho Ông ấy <color>Hoàn thành nhiệm vụ ")
end

function T_L20()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm vụ Giao dịch rượu và đẳng cấp của ngươi đã tăng lên cấp 20. ngươi đã có thể tiếp Tiếp nhận nhiệm vụ giáo huấn Mạnh Viễn Tài. Đi đến hoàn thành nhiệm vụ này, ngươi được phong là Chấp Bát đệ tử được học võ công<color=blue>Hóa Kiếm Vi Di<color>. ","Bước thứ nhất: Đến <color=blue> thôn Thụ Lâm<color>để tìm gặp một vị<color=blue> đệ tử Cái bang<color>, tiếp nhận nhiệm vụ giáo huấn tên khoác lác <color=blue>Mạnh Viễn Tài<color>. ","Bước 2: Tìm được Mạnh Viễn Tài, đánh bại hắn.","Bước thứ ba: Trở về<color=blue>Cái Bang<color>, gặp<color=blue>Mạnh Thương Lương<color>Phục mệnh, hoàn thành nhiệm vụ. ")
end

function T_L30()
	Talk(6,"t_all","Sau khi hoàn thành nhiệm vụ giáo huấn Mạnh Viễn Tài và đẳng cấp của ngươi đã tăng lên 30, ngươi đã có thể tiếp Tiếp nhận nhiệm vụ Náo Quỷ Phong Ba. Đi đến hoàn thành nhiệm vụ này, ngươi được thăng là Chấp Bổng đệ tử. Học được võ công<color=blue>Giáng Long Chưởng; Đả Cẩu Trận<color>. ","Bước thứ nhất: Đến gặp<color=blue>La Khuông Sinh<color>, tiếp nhận nhiệm vụ, thay Ông ta đến<color=blue> Dương Châu gặp Triệu Đà chủ <color>để lấy quyển sách mà <color=red> Ông ta đang viết dở<color>. ","Bước thứ hai: Đến<color=blue>Dương Châu Tứ Vọng Đình<color>gặp được<color=blue>Triệu Đà chủ<color>, thì ra mấy ngày nay đệ tử của Triệu chủ ở<color=blue>Thục cương sơn <color>đã gây nên những chuyện náo loạn, gây ra lời đàm tiếu ","Bước thứ ba: Đi đến <color=blue> Thục Cương sơn <color>, đánh bại đám phục binh <color=blue> người Kim<color>, cứu được để tử Cái bang<color=blue> đang bị chúng bắt<color>. ","Bước thứ tư: Trở về<color=blue>gặp<color>Triệu đà chủ. Ông ấy đã viết xong, <color=red>quyển sách <color>, nhờ ngươi đem về giao cho <color=blue>La Khuông Sinh<color>. ","Bước thứ năm: Trở về<color=blue>Cái Bang<color>, giao<color=red>quyển sách<color> cho<color=blue>La Khuông Sinh<color>, Hoàn thành nhiệm vụ ")
end

function T_L40()
	Talk(6,"t_all","Sau khi hoàn thành nhiệm vụ Náo Quỷ phong ba và đẳng cấp của ngươi tăng lên cấp 40, thì ngươi đã có thể tiếp nhận nhiệm vụ bảo hộ Trương Tuấn. Thông qua việc hoàn thành nhiệm vụ này, ngươi sẽ được thăng là Long Đầu đệ tử được học võ công<color=blue>hoạt Bất Lưu Thủ<color>. ","Bước thứ nhất: Đi tìm Truyền công trưởng lão <color=blue>Ngụy Tủ công<color>, Tiếp nhận nhiệm vụ: Tiêu diệt<color=blue>bọn sát thủ<color>người Kim đang <color=blue>mai phục ở La Tiêu sơn <color>, bảo vệ <color=blue>Trương Tuấn<color>an toàn ","Bước thứ hai: Đến <color=blue> Long Quan động ở La Tiêu sơn <color> tìm thấy và tiêu diệt bọn sát thủ Kim quốc<color=blue>đang mai phục ở đó<color>, ngươi nhất định phải lấy được một bức <color=red>mật hàm<color>. ","Bước thứ ba: Trở về Cái Bang<color=blue>gặp<color>Ngụy Tử Ông, giao<color=red> mật hàm <color> cho<color=blue>Ngụy Tử Ông<color>, thì ra trong bức mật hàm đó đã viết đầy đủ tên những quan trong triều đình cấu kết với Kim quốc, yêu cầu đem bức, <color=red> mật hàm <color>giao cho <color=blue>Trương Tuấn<color>. ","Bước thứ tư: Đến <color=blue> một lữ quán bí mật ở Dương Châu<color>tìm Trương Tuấn<color=blue> <color>, giao bức mật hàm cho Ông ấy. ","Bước thứ năm: Trở lại<color=blue> Cái Bang<color>, gặp<color=blue> Ngụy Tử công<color> báo tin, hoàn thành nhiệm vụ ")
end

function T_L50()
	Talk(10,"t_all","Sau khi hoàn thành nhiệm vụ bảo hộ Trương Tuấn và đẳng cấp của ngươi đã tăng lên cấp 50, thì ngươi có thể tiếp nhận nhiệm vụ Bản đồ Trung Nguyên. Đi đến hoàn thành nhiệm vụ này, ngươi được phong là Đại Long Đầu. Học được võ công<color=blue> Bổng Đả ác Cẩu; Kháng Long Hữu bối <color>. ","Bước thứ nhất: Đến gặp bang chủ<color=blue>Hà Nhân Ngã<color>để tiếp nhận nhiệm vụ. giao<color=red>bức bản đồ Trung Nguyên<color>mang đến<color=blue>Lâm An<color> giao cho triều đình ","Bước thứ hai: Trước<color=blue>cửa Hoàng Cung<color>, bị vệ binh ngăn cản, không có lệnh bài thông hành thì không thể vào được Hoàng cung ","Bước thứ ba: Tìm được <color=blue> Trương Tuấn <color>, yêu cầu cho mượn tấm lệnh bài thông hành <color=red>để vào Hoàng Cung<color>. ","Bước thứ tư: Trở lại<color=blue>trước cửa Hoàng Cung<color>, sau khi đối thoại với vệ binh, đi vào Hoàng Cung, gặp lão thái giám<color=blue>Tào công công<color>, giao <color=red>bức bản đồ Trung Nguyên <color> cho hắn ","Bước thứ năm: Quay lại <color=blue> chỗ <color> Trương Tuấn, phát hiện ra lão Tào công công đó sớm đã câu kết với Kim quốc. Bức bản đồ đó đã bị gạt lấy mất rồi ","Bước thứ sáu: Lần thứ ba quay lại <color=blue> cổng Hoàng cung <color>, lần này Tào công công sớm đã đoán trước, có được lệnh bài thông hành vẫn không thể vào được Hoàng Cung. ","Bước thứ bảy: ngươi phải hối lộ <color=blue> tên tiểu thái giám ở cổng bên <color>, đi vào Hoàng cung lần nữa tại <color=blue> một mật đạo ở Ngự Hoa viên <color> tìm gặp được <color=blue>Tào công công<color>. Sau khi đánh bại bọn vệ sĩ, đoạt lại< color=red>Bản đồ Trung Nguyên<color>. ","Bước thứ tám: ngươi quay lại <color=blue> gặp <color>Trương Tuấn, đưa<color=red>bức Bản đồ Trung Nguyên <color>cho Ông ta. ","Bước thứ chín: Trở về<color=blue>Cái Bang<color>, gặp<color=blue>Hà Nhân Ngã<color> báo tin, hoàn thành nhiệm vụ. ")
end

function T_L60()
	Talk(4,"t_all","Hoàn thành nhiệm vụ Trung Nguyên địa đồ và đẳng cấp trên 50, ngươi có thể tiếp nhận nhiệm vụ xuất sư. Thông qua hoàn thành nhiệm vụ này, ngươi được phong làm Tiêu Dao Thần Cái, thuận lợi xuất sư.","Bước thứ nhất: Đến gặp Chưởng Bát trưởng lão <color=blue>Xá tam Trượng<color>để tiếp nhận nhiệm vụ, <color=blue>Tường Vân động<color>để tìm<color=red>9 cái túi vải<color>. ","Bước thứ hai: Vào<color=blue>Tường Vân động<color>tìm trong một cái Bảo rương<color=blue>tìm được<color>, 9 cái<color=red>túi vải<color>. ","Bước thứ ba: Trở lại<color=blue>Cái Bang <color>, giao <color=red> 9 cái túi vải <color>giao cho Chưởng Bát trưởng lão <color=blue>Xá tam Trượng, <color>, hoàn thành nhiệm vụ ")
end

function T_return()
	Talk(3,"t_all","Thông qua Trùng phản sư môn, ngươi được thăng là trưởng lão 9 túi. Học được Tuyệt Học chính phái<color=blue>: Tiêu diêu công và Túy điệp cuồng vũ<color>. ","Bước thứ nhất: Sau khi đẳng cấp của ngươi đã vượt qua 60, ngươi đi gặp bang chủ<color=blue>Hà Nhân Ngã<color>, xin được quay lại Cái bang ","Bước thứ hai: Thông qua đóng góp<color=red>50000 lượng bạc trắng <color>, quay lại Cái Bang ")
end

----------------- 结束 ---------------------------
function nothing()
end
