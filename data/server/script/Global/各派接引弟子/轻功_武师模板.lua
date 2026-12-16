function learn()
	Say("Dạo này không hiểu sao lại có nhiều người đến tìm ta thế! Đừng nói là ngươi cũng tìm ta nhé!", 2, "Ta muốn học Khinh công/education_fly", "Không có gì! Chỉ là đi ngang qua thôi!/no")
end

function education_fly()
	UTask_world32 = GetTask(32)
	if (UTask_world32 == 0) then
		if (GetLevel() >= 2) then		-- 轻功任务开始
			Say("Võ học 'ngoài luyện gân cốt, trong luyện khí công'. Học võ phải tập cả trong lẫn ngoài! Xem ngươi tư chất thông minh, có muốn học vài chiêu phòng thân không? Học phí chỉ có 100 lượng", 2, "Học/yes", "Không học/no")
		else
			Talk(1,"","Hạ luyện tam phục, Đông luyện tam cửu. Võ nghệ không phải một ngày mà thành!")
		end
	elseif (UTask_world32 < 20) then			-- 为以前学会的或学了一半的人做转换
		Talk(1,"task_convert","Ta đã thay đổi phương pháp luyện khinh công. Để ta xem ngươi đã học đến giai đoạn nào rồi!")
	elseif (UTask_world32 < 70) then
		i = 70 - UTask_world32
		Talk(1,"","Võ Sư: Ngươi luyện tập vẫn chưa đủ, tiếp theo hãy đi đánh "..i.."cọc gỗ.")
	elseif (UTask_world32 == 70) then
		Talk(1,"","Ngoại lực càng mạnh thì khả năng chiến đấu của ngươi càng cao. Tiếp theo ngươi hãy đi đánh bao cát. Chú ý tốc độ xuất chiêu!")
		SetTask(32,80)
	elseif (UTask_world32 < 130) then
		i = 130 - UTask_world32
		Talk(1,"","Võ Sư: Ngươi luyện tập vẫn chưa đủ, tiếp theo hãy đi đánh "..i.."bao cát.")
	elseif (UTask_world32 == 130) then
		Talk(1,"","Luyện quyền không luyện công, đến già cũng bằng không. Nội công sung mãn thì có thể học võ công cao thâm! Bây giờ hãy đi đánh Mộc nhân")
		SetTask(32,140)
	elseif (UTask_world32 < 190) then
		i = 190 - UTask_world32
		Talk(1,"","Võ Sư: Ngươi luyện tập vẫn chưa đủ, tiếp theo hãy đi đánh "..i.."Mộc Nhân.")
	elseif (UTask_world32 == 190) then		-- 轻功任务完成
		Talk(1,"","Bây giờ ta dạy ngươi khinh công! Sử dụng khinh công có thể nhanh chóng thoát khỏi nơi nguy hiểm")
		if (HaveMagic(210) == -1) then		-- 必须没有技能的才给技能
			AddMagic(210,1)
		end
		SetTask(32,200)
		Msg2Player("Chúc mừng bạn học được khinh công!")
	elseif (UTask_world32 >= 200) then
		Talk(1,"","Ta đã không còn gì để dạy ngươi nữa rồi! Nên nhớ siêng năng khổ luyện! Sau này có thể tùy ý đến đây luyện tập!")
	else
		Talk(1,"","Hạ luyện tam phục, Đông luyện tam cửu. Võ nghệ không phải một ngày mà thành!")
	end
end;

function yes()
	if (GetCash() >= 100) then
		Pay(100)
		Talk(1,"","Luyện võ phải bắt đầu từ căn bản! Ngươi hãy đi đánh cọc gỗ đi!")
		SetTask(32,20)
	else
		Talk(1,"","Tìm đủ ngân lượng rồi đến học võ!")
	end
end;


function task_convert()
	UTask_world32 = GetTask(32)
	if (UTask_world32 == 2) then
		SetTask(32,20)
		Talk(1,"","Rất tốt! Hãy đi đánh 50 cọc gỗ để luyện tập căn bản!")
	elseif (UTask_world32 == 4) then
		SetTask(32,80)
		Talk(1,"","Rất tốt! Hãy đi đánh 50 bao cát để luyện tập cứng cáp!")
	elseif (UTask_world32 == 6) then
		SetTask(32,140)
		Talk(1,"","Rất tốt! Hãy đi đánh 50 Mộc nhân để luyện tập Nội công!")
	elseif (UTask_world32 == 10) then
		SetTask(32,200)
		Talk(1,"","Ngươi đã học được khinh công rồi,vậy ta cũng không còn gì dạy ngươi nữa!")
	else
		SetTask(32,0)
		Talk(1,"","Phương pháp học của ngươi trước đây dường như không đúng! Ngươi lại bắt đầu đánh lại cột gỗ nhiều lần nữa đi!")
	end
end

function no()
	Talk(1,"","Không có danh sư chỉ điểm thì có học cả đời cũng không đến được cảnh giới võ học!")
end
