-- 算命先生.lua 看声望值的算命先生
-- By Dan_Deng(2003-11-11)

sexhead = {"Thiếu hiệp","Nữ hiệp"}


function main()
	if (GetSex() == 0) then			-- 男女用不同的对话
		Say("Vị thiếu hiệp này khí phách bất phàm!  Có muốn biết tương lai sáng lạn của mình không? Chỉ cần 5000 lượng! ",2,"Được! Để ta xem thử /view_repute_yes","Không cần đâu/no")
	else
		Say("Vị nữ hiệp này khí phách bất phàm!  Có muốn biết tương lai sáng lạn của mình không? Chỉ cần 5000 lượng! ",2,"Được! Để ta xem thử /view_repute_yes","Không cần đâu/no")
	end
end

function view_repute_yes()
	if not (GetRepute and GetReputeLevel) then
		Talk(1,"","Tính năng danh vọng chưa mở.")
		return 0
	end
	if (GetCash() < 500) then
		Talk(1,"","lại một người không có tiền nữa, làm phí mất nửa ngày trời")		
		return 0
	end
	Pay(500)
	repute_exp = GetRepute()
	repute_lvl = GetReputeLevel(repute_exp)
	if (repute_lvl == -1) then			-- 出错时
		Talk(1,"","Tự cổ anh tài đa khổ ải!  Gian nan là điều khó tránh khỏi!  Nhớ thương xuyên vái thiên thần cầu phúc nhé! ")
	elseif (repute_lvl == 0) then
		Talk(2,"","Xưa nay anh hùng thường khổ ải, hiện giờ ngươi đang gặp khốn khó, thậm chí danh vọng giang hồ của ngươi cũng đang có vấn đề. Xin hãy đi gặp Thiên Thần cầu phúc đi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Bá Tánh Bình Dân <color> ")
	elseif (repute_lvl == 1) then
		Talk(2,"","Thần Long giả làm người trần gian. Ngươi mặc dù hiện giờ đang long đong, nhưng sẽ phát triển rất nhanh, người tinh ý sẽ phát hiện ra ngươi là thiên tài ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> người mới Tái Xuất giang hồ <color> ")
	elseif (repute_lvl == 2) then
		Talk(2,"","Xưa nay Anh hùng thường khổ ải, hiện giờ ngươi đang gặp khốn khó, thậm chí danh vọng giang hồ cũng đang có vấn đề. Xin hãy đi gặp thánh thần cầu phúc đi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Vô Danh Tiểu Tốt <color> ")
	elseif (repute_lvl == 3) then
		Talk(2,"","Xưa nay Anh hùng thường khổ ải, hiện giờ ngươi đang gặp khốn khó, thậm chí danh vọng giang hồ cũng đang có vấn đề. Xin hãy đi gặp thánh thần cầu phúc đi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Mặc Mặc Vô Văn <color> ")
	elseif (repute_lvl == 4) then
		Talk(2,"","Ngươi đã có nhiều kinh nghiệm giang hồ. Bản lĩnh đã dần dần thể hiện, các Anh hùng hiệp nghĩa trong giang hồ đã dần dần chú ý đến Ngươi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Sơ Hiển Phong Mang <color> ")
	elseif (repute_lvl == 5) then
		Talk(2,"","Ngươi đã có nhiều kinh nghiệm giang hồ. Bản lĩnh đã dần dần thể hiện, các Anh hùng hiệp nghĩa trong giang hồ đã dần dần chú ý đến Ngươi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Tiểu Hữu Danh Khí <color> ")
	elseif (repute_lvl == 6) then
		Talk(2,"","Ngươi đã có nhiều kinh nghiệm giang hồ. Bản lĩnh đã dần dần thể hiện, các Anh hùng hiệp nghĩa trong giang hồ đã dần dần chú ý đến Ngươi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Danh Đầu Hưởng Lượng <color> ")
	elseif (repute_lvl == 7) then
		Talk(2,"","Ngươi đã có nhiều kinh nghiệm giang hồ. Bản lĩnh đã dần thể hiện, các anh hùng hiệp nghĩa trong giang hồ đã dần dần chú ý đến ngươi. ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Uy Trấn Nhất phương <color> ")
	elseif (repute_lvl == 8) then
		Talk(2,"","Ngươi đã có nhiều kinh nghiệm giang hồ. Bản lĩnh đã dần thể hiện, các anh hùng hiệp nghĩa trong giang hồ đã dần dần chú ý đến ngươi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Ngạo Thị Quần Hùng <color> ")
	elseif (repute_lvl == 9) then
		Talk(2,"","Danh vọng giang hồ đã tăng lên tột đỉnh, giang hồ tôn ngươi là: Nhất Đại Tông sư, Võ Lâm Đại Hiệp ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Nhất Đại Tông Sư <color> ")
	else
		Talk(2,"","Ngươi đã có nhiều kinh nghiệm giang hồ. Bản lĩnh đã dần dần thể hiện, các anh hùng hiệp nghĩa đã dần dần chú ý đến ngươi ","Danh vọng giang hồ của ngươi hiện giờ là "..repute_exp.."giang hồ xem ngươi hiện giờ là <color=red> Tiếu Ngạo giang hồ <color> ")
	end
end

function no()
end
