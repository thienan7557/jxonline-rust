--description: 天忍教右护法耶律辟离　天忍40级任务
--author: yuanlan	
--date: 2003/5/19
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
--Dan_Deng(2003-07-24), 加入重返门派任务
-- Update: Dan_Deng(2003-08-14)
-- Update: Dan_Deng(2003-09-21)重新设计重返门派与镇派绝学相关（取消与此脚本相关部份）

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_tr = GetTask(4)
	if (GetSeries() == 3) and (GetFaction() == "天忍教") then
		if (UTask_tr == 40*256) and (GetLevel() >= 40) then		-- 40级任务启动
			Say("Theo tin báo về, trọng thần Thái Uý của Triều đình <color=Red>Liệu Kỳ<color> vốn là gián điệp của Tống triều, tuy ông ta đã cáo lão hồi hương, nhưng cũng không thể để ông ta rời khỏi Kim quốc. Tin tức cho biết, Liệu Kỳ chuẩn bị theo đường <color=Red>Kiếm Các<color> về Tứ Xuyên, ta phái ngươi đi tiêu diệt hắn, nhất định phải biến Kiếm Các Thục Đạo thành mồ chôn thây hắn!", 2, "Thuộc hạ tuân mệnh/L40_get_yes", "Thuộc hạ e rằng không đảm nhiệm nổi/L40_get_no")
		elseif (UTask_tr == 40*256+20) and (HaveItem(159) == 1) then
			Talk(1,"L40_prise", "Đây là bức mật thư thuộc hạ lấy được trên người Liệu Kỳ.")
		elseif (UTask_tr >= 10*256) and (UTask_tr < 40*256) then					--尚未接40级任务
			Talk(1,"","Luyện binh nghìn ngày, dùng trong một trận, chỉ cần toàn tâm toàn ý phụng mệnh bổn giáo, bổn giáo sẽ không bạc đãi ngươi!")
		elseif (UTask_tr > 40*256) and (UTask_tr < 50*256) then					--已经接到40级任务，尚未完成
			Talk(1,"","Tin báo <color=Red>Liệu Kỳ<color> đã đến <color=Red>Tỏa Vân Động<color> ở Kiếm Các Thục Đạo, địa hình ở đó rất phức tạp, ngươi có thể đưa ít tiền để <color=Red>Ô Đàn Chủ<color> đưa ngươi đi, hãy đi nhanh đi!")
		else							--已经完成40级任务，尚未出师
			Talk(1,"","Những kẻ phản bội bổn giáo, ha ha…Ta quyết cho bọn chúng sống không Được!chết cũng không xong!")
		end
	elseif (UTask_tr >= 70) then							--已经出师
		Talk(1,"","Nghĩ kỹ chưa? Muốn ở lại đây, hay Nam hạ Trung Nguyên?")
	else
		Talk(1,"","Ngươi là ai? Chẳng lẽ là gián điệp của Trung Nguyên?")
	end
end;

function L40_get_yes()
	Talk(1,"","Tin báo <color=Red>Liệu Kỳ<color> đã đến <color=Red>Tỏa Vân Động<color> ở Kiếm Các Thục Đạo, địa hình ở đó rất phức tạp, ngươi có thể đưa ít tiền để <color=Red>Ô Đàn Chủ<color> đưa ngươi đi, hãy đi nhanh đi!")
	SetTask(4, 40*256+20)
	AddNote("Tại tầng thứ ba Thiên Nhẫn giáo gặp Hữu Hộ Pháp Gia Luật Tị Li, nhận nhiệm vụ hành thích, đến Tỏa Vân động thích sát gian tế Liệu Kỳ ")
	Msg2Player("Tại tầng thứ ba Thiên Nhẫn giáo gặp Hữu Hộ Pháp Gia Luật Tị Li, nhận nhiệm vụ hành thích, đến Tỏa Vân động thích sát gian tế Liệu Kỳ ")
end;

function L40_get_no()
	Talk(1,"","Chuyện nhỏ này mà ngươi cũng làm không xong, bổn giáo nuôi ngươi để làm gì?")
end;

function L40_prise()
	Talk(1, "", "Làm thật tốt! Lần này ngươi đã lập công lớn, ta nhất định sẽ nói tốt ngươi với Giáo chủ!")
	SetRank(59)
	DelItem(159)
	SetTask(4, 50*256)
--	AddMagic(364)
--	AddMagic(146)				-- 五行阵
	add_tr(50)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng bạn! Được phong là: Chưởng Kỳ sứ! Học được võ công Bi Tô Thanh Phong. ")
	AddNote("Quay lại Thiên Nhẫn Giáo, đưa bức mật thư cho Hữu Hộ Pháp Gia Luật Tị Li, hoàn thành nhiệm vụ hành thích. Thăng cấp Chưởng Kỳ Sứ. ")
end;
