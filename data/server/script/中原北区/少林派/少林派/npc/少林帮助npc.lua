-- 少林派帮助NPC
-- By: Dan_Deng(2003-12-01)

function main(sel)
	UTask_sl = GetTask(7)
	player_faction = GetFaction()
	if (player_faction == "少林派") then		-- 本门弟子
		RestoreLife()		-- 本门免费治疗
		RestoreMana()
		RestoreStamina()
		Say("Bổn tự đã có từ ngàn năm lịch sử, về phương diện võ nghệ có thể đến tìm Phương trượng hay các vị thủ tọa mà hỏi, còn vấn đề khác có thể đến hỏi bần tăng là được.",4,"Tìm hiểu điển cố bổn môn/faction","Tìm hiểu các vị tôn trưởng/member","Tìm hiểu nhiệm vụ /task_get","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 70*256) then				-- 本门出师
		Say("Lúc trước người từ Mộc Nhân Hạng đến La Hán Trận trong khoản thời gian rất ngắn, bây giờ hậu bối ai cũng noi gương ngươi, mau đi xem các sư đệ đi.",4,"Ôn lại chuyện năm xưa bổn môn/faction","Nhìn lại đạo hữu năm xưa/member","Ta còn có thể giúp gì không/task_get","Không hỏi nữa!/nothing")
	elseif (player_faction ~= "") then			-- 非本门出师、其它门派（门派不为空即指非新手）
		Say("Hoan nghênh đến với Thiếu Lâm! Các vị có thể tự túc du ngoạn trong tự. Có vấn đề gì thì cứ đến hỏi lão nạp.",3,"Tìm hiểu quý phái/faction","Tìm hiểu các vị đạo trưởng/member","Không hỏi nữa!/nothing")
	else													-- 新手
		Say("Hoan nghênh đến với Thiếu Lâm Tự! Không biết đến bái sư hay lễ Phật vậy?",4,"Tìm hiểu quý phái/faction","Tìm hiểu các vị đạo trưởng/member","Tìm hiểu điều kiện nhập môn/task_get","Không hỏi nữa!/nothing")
	end
end

----------------- 门派介绍部份 ----------------------------
function faction()
	Say("Ngươi muốn biết về bộ phận nào trong Thiếu Lâm đây?",5,"Khởi nguyên môn phái/F1","Vị trí địa lý /F2","Địa vị giang hồ /F3","Đặc sắc môn phái/F4","Không hỏi nữa!/nothing")
end

function F1()
	Say("Bổn tự được sáng lập tại Bắc Ngụy Hiếu Văn Đế Thái Hòa Thập Cửu Niên (Công nguyên 49 năm) . Thiên Trúc tăng nhân Bạt Đà từ Tây Vực đến Trung Nguyên, do Hiếu Văn Đế tại Thiếu Thất Sơn xây dựng lên chùa Thiếu Lâm để cung dưỡng. 30 năm sau, Nam Thiên Trúc tăng nhân Bồ Đề Đạt Ma đến Thiếu Lâm Tự, chiêu nạp đệ tử, truyền thụ Thiền Tông, chính vì thế đã trở thành Phật giáo Thiền Tông khai sơn Tổ Sư.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F2()
	Say("Bổn tự nằm tại Tỉnh Hà Nam Tung Sơn, Tung Sơn là do các dãy núi hình thành, bên Đông là Thái Thất Sơn, bên Tây là Thiếu Thất Sơn, mỗi bên có 16 đỉnh, đỉnh nào cũng nổi danh, bổn tự tọa lạc tại Trúc Lâm Mao Thất, Thiếu Thất Sơn Ngũ Nhu Phong Hạ, cố danh 'Thiếu Lâm'.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F3()
	Say("Bổn phái từ trước giờ được xưng tụng là võ lâm đệ nhất môn phái, được xem là Thái Sơn Bắc Đẩu của Võ Lâm Trung Nguyên. Tăng chúng trong Thiếu Lâm Tự xưa nay có truyền thống học võ, với '72 tuyệt kỹ của Thiếu Lâm' đã vang danh thiên hạ.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F4()
	Say("Bổn phái có truyền thống bái Phật và luyện võ, đệ tử trong môn võ công cao siêu, lại có tính nghĩa hiệp. Đệ tử bổn phái là nam giới phân ra có đệ tử xuất gia và đệ tử tục gia hai loại, xuất gia đệ tử tu luyện trong tự, còn tục gia đệ tử phân rải rác khắp nơi, hành hiệp trượng nghĩa.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 成员介绍部份 ----------------------------
function member()
	Say("Ngươi muốn biết vấn đề gì của bổn tự?",9,"Phương Trượng Huyền Nhân đại sư /M01","Đạt Ma đường đầu tọa Huyền Bi/M02","Bàn Nhược đường đầu tọa Huyền Giác/M03","Tàng Kinh các đầu tọa Huyền Từ /M04","La Hán đường đầu tọa Huyền Nan/M05","Trừng Mạc/M101","Trừng Tiết/M102","Trừng Vi/M103","Không hỏi nữa!/nothing")
end

function M01()
	Say("phương trượng Huyền Nhất đại sư  Vị trí: phương trượng Thiền phòng  Tọa độ: 230,184<enter> Trí tuệ xuất chúng, võ nghệ cao cường, khiêm nhường độ lượng ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M02()
	Say("Đạt Ma Đường đầu tọa Huyền Bi  Vị trí: Đạt Ma Đường  Tọa độ: 210,188<enter> Là người thiết diện vô tư, công chính nghiêm minh, tuy có lúc hơi giáo điều nhưng rất được các đệ tử yêu quý ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M03()
	Say("Bàn Nhược đường đầu tọa Huyền Giác  Vị trí: hồ Phóng sinh  Tọa độ: 220,193<enter> Căm ghét cái ác, tính nóng như lửa, khảng khái hào hiệp",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M04()
	Say("Chủ tọa Tàng Kinh các Huyền Từ       Vị trí: Tàng Kinh các       Tọa độ: 218,190<enter> có tài thao lược, thông biết mọi sự, là một con mọt sách, là người thích hòa bình, ghét tranh đấu với người khác, phàm chuyện gì cũng lấy chữ nhẫn làm đầu, có lúc hơi cổ hủ ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M05()
	Say("La Hán đường đầu tọa Huyền Nan  Vị trí: La Hán Đường  Tọa độ: 201,192<enter> Trọng quan niệm địa vị xã hội, là người cao ngạo, tranh cường háo thắng, luôn muốn cùng Đạt Ma viện thủ tọa Huyền Bi tranh tài cao thấp. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M101()
	Say("Trừng Mạc  Vị trí: Quãng trường  Tọa độ: 211,196  Phụ trách: Giao dịch binh khí ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M102()
	Say("Trừng Tiết  Vị trí: Quãng trường  Tọa độ: 209,194  Phụ trách: Giao dịch trang bị ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M103()
	Say("Trừng Vi  Vị trí: Quãng trường  Tọa độ: 208,195  Phụ trách: Giao dịch Dược phẩm",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 任务介绍部份 ----------------------------
function task_get()
	UTask_sl = GetTask(7)
	if (UTask_sl < 10*256) then	-- 未入门
		Say("Ngươi hiện chưa nhập môn, muốn nhập môn đến các Tân Thủ thôn gặp Đệ tử tiếp dẫn",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_enroll","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 10*256) and (UTask_sl < 20*256) then
		Say(" Ngươi hiện đang tiếp nhận là nhiệm vụ Mộc Nhân Hạng",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L10","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 20*256) and (UTask_sl < 30*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Di nhân",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L20","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 30*256) and (UTask_sl < 40*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Tháp lâm nghi tung",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L30","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 40*256) and (UTask_sl < 50*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Tịch Diệt Nhị Tăng",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L40","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 50*256) and (UTask_sl < 60*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Dịch Cốt Kinh",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L50","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 60*256) and (UTask_sl < 70*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ La Hán Trận,",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L60","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_sl >= 70*256) and (UTask_sl < 80*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Trùng phản sư môn",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_return","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	else
		Say("Ngươi có thể tự do ra vào môn phái, tạm thời không có nhiệm vụ mới",3,"Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	end
end

function T_all()
	Say("Muốn tìm hiểu nhiệm vụ gì?",10,"Nhiệm vụ nhập môn/T_enroll","Nhiệm vụ Mộc Nhân hạng/T_L10","Nhiệm vụ Di nhân/T_L20","Nhiệm vụ Tháp Lâm nghi tung/T_L30","Nhiệm vụ Tịch Diệt Nhị tăng/T_L40","Nhiệm vụ Dịch Cốt Kinh/T_L50","Nhiệm vụ La Hán trận/T_L60","Nhiệm vụ trùng phản sư môn/T_return","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function T_enroll()
	Talk(1,"t_all","Muốn nhập môn học nghệ, chỉ cần thuộc hệ Kim và đạt cấp 10. Đến đối thoại với đệ tử tiếp dẫn Thiếu lâm tại các Tân thủ thôn là được. Sau khi nhập môn, lần lượt hoàn thành nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư là có thể xuất sư.")
end

function T_L10()
	Talk(4,"t_all","Sau khi nhập môn và đạt đến cấp 10, có thể tiếp nhận nhiệm vụ Mộc Nhân hạng. Hoàn thành nhiệm vụ này, ngươi sẽ được phong là Hộ Viện Võ Tăng, học được võ công Thiếu Lâm Quyền pháp, Thiếu Lâm Côn pháp, Thiếu Lâm Đao pháp.","Bước 1: Đến Thiền phòng gặp phương trượng, tiếp nhận nhiệm vụ Mộc Nhân hạng, đi lấy Kim Liên hoa.","Bước 2: Đi vào hẻm Mộc nhân, đánh bại Mộc nhân, sẽ có 30% cơ hội lấy được Kim Liên hoa.","Bước 3: Trở lại Thiền phòng giao Kim Liên hoa cho Huyền Nhân phương trượng, hoàn thành nhiệm vụ.")
end

function T_L20()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm vụ Mộc nhân hạng và đạt đến cấp 20, ngươi có thể tiếp nhận nhiệm vụ Man Di. Hoàn thành nhiệm vụ này, ngươi được phong là Hộ Trì Kim Cang, học được võ công Bất Động Minh Vương","Bước 1: Đến Đạt Ma Đường gặp Huyền Bi, tiếp nhận nhiệm vụ, đến Phục Ngưu sơn Tây giáo huấn 5 tên Man Di.","Bước 2: Đến Phục Ngưu sơn Tây, lần lượt đánh bại 5 tên Man Di.","Bước 3: Trở lại Đạt Ma Đường, gặp Huyền Bi phục mệnh, hoàn thành nhiệm vụ.")
end

function T_L30()
	Talk(5,"t_all","Sau khi hoàn thành nhiệm vụ Man Di và đạt đến trên cấp 30, ngươi có thể tiếp nhận nhiệm vụ Tháp Lâm Nghi Tung. Hoàn thành nhiệm vụ này, ngươi được phong là Hộ pháp La Hán, học được võ công La Hán Trận","Bước 1: Đến hồ Phóng sinh gặp Huyền Giác, tiếp nhận nhiệm vụ, đến Tháp Lâm đánh bại những kẻ có hành tung mờ ám.","Bước 2: Đến Tháp Lâm, đánh bại bọn chúng, phát hiện bọn chúng chính là gián điệp của Kim Quốc, đồng đảng bọn chúng đã đánh cắp 'Bát Nhã Tâm Kinh', chạy đến Kim Quang Động.","Bước 3: Đến Kim Quang Động, đánh bại gián điệp Kim Quốc, đoạt lại 'Bát Nhã Tâm Kinh'.","Bước 4: Quay lại hồ Phóng sinh, giao 'Bát Nhã Tâm Kinh' cho Huyền Giác, hoàn thành nhiệm vụ.")
end

function T_L40()
	Talk(6,"t_all","Sau khi hoàn thành nhiệm vụ Tháp Lâm Nghi Tung và đạt trên cấp 40, ngươi có thể tiếp nhận nhiệm vụ Tịch Diệt Nhị Tăng. Hoàn thành nhiệm vụ này, ngươi được phong là Truyền Kinh La Hán, học được võ công Sư Tử Hống","Bước 1: Đến Phương Trượng Thiền Phòng gặp Huyền Nhân Phương Trượng, tiếp nhận nhiệm vụ, tìm Tịch Diệt nhị thần tăng thỉnh giáo chuyện thiên hạ cục thế.","Bước 2: Đến Mật Thất phía sau núi, trả lời chính xác câu hỏi để vào mật thất.","Bước 3: Đánh bại bọn người đồng trong mật thất, có thể mở cửa sổ biết được khẩu quyết để nói chuyện với Nhị Tăng.","Bước 4: Đến phía trước cửa sổ nhỏ cuối Mật Thất, đọc chính xác khẩu quyết, thỉnh giáo thiên hạ cục thế từ Nhị Tăng.","Bước 5: Quay lại Phương Trượng Thiền Phòng, truyền đạt chính xác điều Nhị Tăng đã nói cho Huyền Nhân phương trượng nghe, hoàn thành nhiệm vụ. Nếu quên, có thể đi thỉnh giáo lại.")
end

function T_L50()
	Talk(6,"t_all","Sau khi hoàn thành nhiệm vụ Tịch Diệt Nhị Tăng và đạt trên cấp 50, ngươi có thể tiếp nhận nhiệm vụ Dịch Cốt Kinh. Hoàn thành nhiệm vụ này, ngươi được phong là Phục Ma Thiên Vương, học được võ công Ma Ha Vô Lượng, Long Trảo Hổ Trảo, Hoành Tảo Lục Hợp","Bước 1: Đến Tàng Kinh Các gặp Huyền Từ, tiếp nhận nhiệm vụ, tìm Trừng Viễn liều mạng lấy lại 'Dịch Cốt Kinh' trong Tàng Kinh Các.","Bước 2: Đến khu luyện võ đối thoại với Tiểu hòa thượng Trừng Tâm, biết được có thể dùng một con gà quay để Trừng tâm nói ra bí mật của Trừng Viễn.","Bước 3: Đến Tửu lầu ở Biện Kinh mua một con gà quay, sau đó quay lại tìm Trừng Tâm biết được bí mật.","Bước 4: Căn cứ lời nói của Trừng Tâm, đến tìm dưới tảng đá to trong rừng tùng sau núi lấy được 'Dịch Cốt Kinh'.","Bước 5: Quay lại Tàng Kinh Các, giao 'Dịch Cốt Kinh' cho Huyền Từ, hoàn thành nhiệm vụ.")
end

function T_L60()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm vụ Dịch Cốt Kinh và đạt trên cấp 50, ngươi có thể nhận nhiệm vụ La Hán trận. Hoàn thành nhiệm vụ này, ngươi được phong là Vô Lượng Thích Tôn, thuận lợi xuất sư.","Bước 1: Đến La Hán Đường gặp Huyền Nan, tiếp nhận nhiệm vụ, vào La Hán Trận lấy bốn tín vật: tràng hạt, thiền trượng, Mộc ngư và bát nhà sư.","Bước 2: Vào La Hán Trận, đánh bại quái vật lấy được bốn tín vật.","Bước 3: Quay lại La Hán Đường, giao tín vật cho Huyền Nan, hoàn thành nhiệm vụ.")
end

function T_return()
	Talk(3,"t_all","Sau khi hoàn thành nhiệm vụ Trùng phản sư môn, ngươi được phong là Hộ Pháp Trưởng Lão, học được võ công trấn phái Dịch Cân Kinh, Như Lai Thiên Diệp","Bước 1: Sau khi đạt cấp 60 trở lên, đến Phương Trượng Thiền Phòng gặp Huyền Nhân Phương Trượng, xin trùng phản Thiếu Lâm phái.","Bước 2: Giao nộp 50000 lượng bạc, trùng phản Thiếu Lâm phái.")
end

----------------- 结束 ---------------------------
function nothing()
end
