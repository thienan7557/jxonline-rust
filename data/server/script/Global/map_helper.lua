function main(sel)
	Say(npc_name..": Tuy không phải là người trong giang hồ, nhưng hàng ngày ta thấy các ngươi qua lại rất nhiều lần. Không phải khoác lác vì hoàn cảnh các ngươi ta hiểu rất rõ. ", 3, "Tìm hiểu khu vực luyện công/map_help", "Tán gẫu/default_talk", "Rời khỏi/no")
end

lv_str={	"Không đến cấp 10 ","Hơn 10 cấp ","Hơn 20 cấp ","Hơn 30 cấp ","Hơn 40 cấp ","Hơn 50 cấp ","Hơn 60 cấp ","Hơn 70 cấp ","Hơn 80 cấp ","Hơn 90 cấp "}
map0 = {	"Các Tân thủ thôn ",
			"Gần bên Bổn môn, các thành thị nổi danh ",
			"Kiếm Các Trung Nguyên, Kiếm Các Tây Nam, Kiếm Các Tây Bắc, La Tiêu sơn, Vũ Lăng sơn, Tần Lăng ",
			"Thục Cương sơn, Miêu Lĩnh, Yến tử động, và Dược Vương động tầng 1, Khoái Hoạt Lâm ",
			"Kinh Hoàng động, Phục Ngưu sơn Tây, Điểm Thương động tầng 3, Thiếu Lâm mật thất ",
			"Hưởng Thủy động, Thiên Tâm động, và Động Đình Hồ sơn động, Băng Huyệt Mê Cung ",
			"Thanh Loa đảo, 108 La Hán Trận, và Hoành sơn phái, Tương Dương vệ môn mật đạo ",
			"Đại Tù động, Thanh Loa đảo sơn động, và Linh Cốc động, Lão Hổ động, Lâm Du Quan ",
			"Sa mạc Địa Biểu, Phi Thiên động, Phù Dung động, Lưỡng Thủy động, Băng Hà động, Thanh Khê động, Trường Bạch sơn Cước ",
			"Sa mạc sơn động tầng 1, 2 và Tiến Cúc động, Khoả Lang động, Trường Bạch sơn Nam Lộc, Trường Bạch sơn Bắc Lộc "}
map1 = {	"Các Tân thủ thôn ",
			"Gần bên Bổn môn, các thành thị nổi danh ",
			"Kiếm Các Trung Nguyên, Kiếm Các Tây Nam, Kiếm Các Tây Bắc, La Tiêu sơn, Vũ Lăng sơn, Tần Lăng ",
			"Vũ Di sơn, Tần Lăng tầng 1, và Bạch Vân động, thổ phỉ động ",
			"Thanh Thành sơn, Điểm Thương sơn, và Phong Nhãn động, Điểm Thương động tầng 1, Thần Tiên động ",
			"Hưởng Thủy động, Nghiệt Long động, Bảo Ngọc Hoa động, và Thiên Tầm Tháp tầng 1,2 ",
			"Dương Giác động, Trúc Tơ động tầng 1, và Hoành sơn phái, Thiên Tầm Tháp tầng 3 ",
			"Long Nhãn động, Tần Lăng tầng 2, và Trúc Tơ động tầng 2, Trường Giang Đầu, Lâm Du Quan ",
			"Sa mạc Địa Biểu, Vũ Lăng động, Dương Trung động, Cổ Dương động, Nhạn Thạch động, Dược Vương động tầng 3, Tần Lăng tầng 3, Trường Bạch sơn Cước ",
			"Sa mạc sơn động tầng 1,2,3, và Dược Vương động tầng 4, Tiến Cúc động, Trường Bạch sơn Nam Lộc, Trường Bạch sơn Bắc Lộc "}
map2 = {	"Các Tân thủ thôn ",
			"Gần bên Bổn môn, các thành thị nổi danh ",
			"Kiếm Các Trung Nguyên, Kiếm Các Tây Nam, Kiếm Các Tây Bắc, La Tiêu sơn, Vũ Lăng sơn, Tần Lăng ",
			"Bạch Vân động, Thục Cương sơn, thổ phỉ động, và Phục Ngưu sơn Đông, Kim Quang động ",
			"Phong Nhãn động, Điểm Thương động tầng 1, Thần Tiên động, và Phục Ngưu sơn Tây, Kinh Hoàng động ",
			"Hưởng Thủy động, Thiên Tầm Tháp tầng 1,2, và Tín Tướng tự địa đạo, ác Bá địa đạo ",
			"Thiên Tầm Tháp tầng 3, 108 La Hán Trận, và Cấm địa mê cung, Hoành sơn phái ",
			"Trường Giang Nguyên Đầu, Sơn Bảo động, và Đào Hoa Nguyên, Dược Vương động tầng 2, Lâm Du Quan ",
			"Sa mạc Địa Biểu, Phi Thiên động, Phù Dung động, Dương Trung động, Cổ Dương động, Dược Vương động tầng 3, Trường Bạch sơn Cước ",
			"Sa mạc sơn động tầng 1, 2, 3, và Khoả Lang động, Tiến Cúc động, Trường Bạch sơn Nam Lộc, Trường Bạch sơn Bắc Lộc "}
map3 = {	"Các Tân thủ thôn ",
			"Gần bên Bổn môn, các thành thị nổi danh ",
			"Kiếm Các Trung Nguyên, Kiếm Các Tây Nam, Kiếm Các Tây Bắc, La Tiêu sơn, Vũ Lăng sơn, Tần Lăng ",
			"Phục Ngưu sơn Đông, Kim Quang động, và Tần Lăng tầng 1, Vũ Di sơn ",
			"Tỏa Vân động, Long Cung động, và Điểm Thương động tầng 2, Thanh Thành sơn, Điểm Thương sơn ",
			"Hưởng Thủy động, Biện Kinh Thiết Tháp tầng 1, 2, 3, và Tường Vân động tầng 1, Ngự Hoa Viên sơn động ",
			"Tường Vân động tầng 2, 3, 4, và Thiên Nhẫn Thánh động, Dương Giác động, Trúc Tơ động tầng 1 ",
			"Dược Vương động tầng 2, Lão Hổ động, Tường Vân động 5 tầng, Linh Cốc động, Lâm Du Quan ",
			"Sa mạc Địa Biểu, Vũ Lăng động, Vô danh động, Nhạn Thạch động, Tần Lăng tầng 3, Trường Bạch sơn Cước ",
			"Sa mạc sơn động tầng 1, 2, 3, và Dược Vương động tầng 4, Cán Viên động, Trường Bạch sơn Nam Lộc, Trường Bạch sơn Bắc Lộc "}
map4 = {	"Các Tân thủ thôn ",
			"Gần bên Bổn môn, các thành thị nổi danh ",
			"Kiếm Các Trung Nguyên, Kiếm Các Tây Nam, Kiếm Các Tây Bắc, La Tiêu sơn, Vũ Lăng sơn, Tần Lăng ",
			"Miêu Lĩnh, Dược Vương động tầng 1, Khoái Hoạt Lâm, và Phục Ngưu sơn Đông, Kim Quang động, Tuyết Báo động tầng 1, 2 ",
			"Kiến Tính Phong sơn động, Kê Quán động, Hoàng Hà Nguyên Đầu, và Tỏa Vân động, Điểm Thương động tầng 2 ",
			"Hưởng Thủy động, Băng Huyệt Mê Cung, Lưu Tiên động tầng 1, và Thiết Tháp tầng 1,2,3 ",
			"Hoành sơn phái, Tương Dương Vệ môn mật đạo, và Lưu Tiên động tầng 2,3,4 ",
			"Đào Hoa Nguyên, Lưu Tiên động tầng 5, 6 và Tần Lăng tầng 2, Long Nhãn động, Lâm Du Quan ",
			"Sa mạc Địa Biểu, Lưỡng Thủy động, Vô danh động, Băng Hà động, Thanh Khê động, Trường Bạch sơn Cước ",
			"Sa mạc sơn động tầng 1, 2, 3, và Dược Vương động tầng 4, Cán Viên động, Trường Bạch sơn Nam Lộc, Trường Bạch sơn Bắc Lộc "}

function map_help()
	ser = GetSeries() + 1
	lvl = floor(GetLevel()/10 + 1)
	if (lvl > 10) then lvl = 10 end
	if (ser == 1) then
		Say(npc_name..": Đối với hệ <color=red>Kim  "..lv_str[lvl].."<color>Đối với ngươi mà nói , nơi luyện công tốt nhất gồm c\227"..map0[lvl]..". ",0)
	elseif (ser == 2) then
		Say(npc_name..": Đối với hệ <color=red>Mộc  "..lv_str[lvl].."<color>Đối với ngươi mà nói , nơi luyện công tốt nhất gồm c\227"..map1[lvl]..". ",0)
	elseif (ser == 3) then
		Say(npc_name..": Đối với hệ <color=red>Thủy  "..lv_str[lvl].."<color>Đối với ngươi mà nói , nơi luyện công tốt nhất gồm c\227"..map2[lvl]..". ",0)
	elseif (ser == 4) then
		Say(npc_name..": Đối với hệ <color=red>Hỏa  "..lv_str[lvl].."<color>Đối với ngươi mà nói , nơi luyện công tốt nhất gồm c\227"..map3[lvl]..". ",0)
	else
		Say(npc_name..": Đối với hệ <color=red>Thổ  "..lv_str[lvl].."<color>Đối với ngươi mà nói , nơi luyện công tốt nhất gồm c\227"..map4[lvl]..". ",0)
	end
end

function no()
end
