--description: 武当派单思南　武当50级任务
--author: yuanlan
--date: 2003/5/16
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-17)

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_wd = GetTask(5)
	if (GetFaction() == "武当派") and (GetSeries() == 4) then
		if (UTask_wd == 50*256) and (GetLevel() >= 50) then		-- 50级任务启动
			Say("Đệ tử bổn phái lấy nghĩa hiệp hành tẩu thiên hạ. Thân là đệ tử Võ Đang theo lý phải luôn làm điều thiện. Gần đây ở <color=Red>Thiên Tâm động<color> xuất hiện 1 đám đạo phỉ đứng đầu là <color=Red>Thiết Các<color>. Chúng chuyên cướp của giết người", 2, "Việc nghĩa nên làm /L50_get_yes", "E rằng khó có thể nhận nhiệm vụ /L50_get_no")
		elseif (UTask_wd == 50*256+80) then 			-- 50级任务完成
			Talk(2, "L50_prise", "Đệ tử đã đem toàn bộ số tiền lấy được của bọn thổ phỉ đưa cho dân nghèo.", "Làm Rất tốt! Xứng đáng là đệ tử bổn phái! ")
		elseif (UTask_wd > 50*256) and (UTask_wd < 50*256+50) then					--50级任务第一节，尚未完成
			Talk(1,"","Nơi ẩn náu của bọn thổ phỉ đó ở <color=Red>Thiên Tâm Động<color>, tên cầm đầu là<color=Red>Thiết Các<color>. Nhớ đem toàn bộ <color=Red>ngân lượng<color> tặng cho dân nghèo ở <color=Red>Tương Dương<color>. ")
		elseif (UTask_wd >= 50*256+50) and (UTask_wd < 60*256) then					--50级任务第二节，尚未完成
			AddNote("Trở lại Long Hổ điện gặp Đơn Tư Nam, biết được phải đem toàn bộ ngân lượng giao cho Đặng tẩu nghèo nhất ở Thành bắc. ")
			Msg2Player("Đem toàn bộ ngân lượng tặng cho Đặng tẩu nghèo nhất ở thành Bắc. ")
			Talk(1,"","Nghe nói trong <color=Red>Tương Dương<color> người nghèo nhất là <color=Red>chị dâu Đặng gia<color>, ngươi đem <color=Red>toàn bộ ngân lượng<color> lấy được của bọn thổ phỉ tặng cho chị ta.")
		else					--已经完成50级任务，尚未出师
			Talk(1,"","Ta bình sinh thích nhất giao kết với những người có tình có nghĩa,đại gia ra giang hồ,hành hiệp trượng nghĩa.")
		end
	elseif (UTask_wd >= 70) then									--已经出师
		Talk(1,"","Việc của đời người, cũng đừng quá thương cảm, thiên hạ rộng lớn đủ chỗ để ta dung thân. Hy vọng ngươi bảo trọng! ")
	else
		Talk(1,"","Thiên hạ loạn lạc, sói hổ hợp quần, gây họa thế nhân, gây ra đại hoạ! Ta là người học võ, thấy cảnh như vậy làm sao có thể đứng nhìn, làm sao xứng đáng với hai chữ ' hiệp nghĩa'!")
	end
end;

function L50_get_yes()
	Talk(1,"","Rất tốt! Nhưng đừng quên đem <color=Red>ngân lượng<color> lấy được cho lão bá tánh nghèo khổ trong <color=Red>Tương Dương<color>.")
	SetTask(5, 50*256+20)
	AddNote("Tại điện Long Hổ Võ Đang phái gặp Đơn Tư Nam, nhận nhiệm vụ hành thiện, đi động Thiên Tâm Phục Ngưu sơn vì dân trừ hại. ")
	Msg2Player("Tại điện Long Hổ Võ Đang phái gặp Đơn Tư Nam, nhận nhiệm vụ hành thiện, đi động Thiên Tâm Phục Ngưu sơn vì dân trừ hại. ")
end;

function L50_get_no()
	Talk(1,"","Trừ bạo cho dân là trách nhiệm của người học võ, tại sao ngươi khước từ?")
end;

function L50_prise()
	SetRank(12)
	SetTask(5, 60*256)
--	AddMagic(157)
	add_wd(60)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng Bạn! Bạn đã trở thành Chưởng Kinh Đạo Nhân! Học được võ công Toạ Vọng Vô Ngã của Võ Đang phái. ")
	AddNote("Về tới điện Long Hổ Võ Đang phái, phục mệnh Đơn Tử Nam, hoàn thành nhiệm vụ Nhật hành nhất thiện. Trở thành Chưởng Kinh Đạo Nhân. ")
end;
