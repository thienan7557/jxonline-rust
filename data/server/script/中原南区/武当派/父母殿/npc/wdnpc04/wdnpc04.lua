--description: 武当派姚石门　武当20级任务、重返门派任务
--author: yuanlan	
--date: 2003/5/14
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
--Dan_Deng(2003-07-24), 加入重返门派任务
-- Update: Dan_Deng(2003-08-17)
-- Update: Dan_Deng(2003-09-21)重新设计重返门派与镇派绝学相关（取消与此脚本相关部份）


-- 修改后与邪教主线相关的武当派姚石门珠脚本
-- Edited by peres
-- 2005/01/18

-- T2-rest: cắt Include newtask/xiepai/maintask (hệ nhiệm vụ mới chưa cài)

Include("\\script\\global\\skills_table.lua");

function main()
-- T2-rest: cắt nhánh nhiệm vụ mới newtask (nt_getCamp/task_level40_*, hệ chưa cài); giữ nguyên nhánh nhiệm vụ Võ Đang bên dưới

	UTask_wd = GetTask(5);
	if (GetFaction() == "武当派") and (GetSeries() == 4) then
--		为计时器错误打补丁，变量值为35、学会了武当剑法(151)、未学纯阳心法(156)的，也可以接20级任务（已取消）
--		if ((UTask_wd == 20*256) or (((UTask_wd == 35) or (UTask_wd >= 30*256)) and (HaveMagic(151) >= 0) and (HaveMagic(156) == -1))) and (GetLevel() >= 20) then
		if (UTask_wd == 20*256) and (GetLevel() >= 20) then
			Say("Ta được sư phụ nuôi dưỡng thành người, dạy ta võ công, đối với ta ơn trọng như núi. Mấy ngày nữa là tới lễ thọ 80 tuổi của sư phụ,ta đã lấy tòan bộ tiền dành dụm để mua <color=Red>Thiên Tàm Đạo Bào<color> ở Tương Dương, định biếu sư phụ làm lễ ", 2, "Giúp đỡ tìm kiếm/L20_get_yes", "Ta bận rồi/L20_get_no")
		elseif (UTask_wd == 20*256+20) then
			if (HaveItem(66) == 1) then
				SetTask(5, 20*256+40)
				AddNote("Trở về Phụ Mẫu điện, biết được có thể đến Tương Dương gặp ông chủ tạp hóa tìm cách vá Đạo bào.")
				Msg2Player("Đi Tương Dương gặp ông chủ tạp hóa tìm cách vá Đạo bào.")
				Talk(2, "", "Thật xui quá! Đạo bào đã bị Sói đỏ cắn rách, phải làm sao đây?", "Đạo bào này mua ở tiệm tạp hóa Tương Dương, ta đi <color=Red>Tương Dương<color> tìm <color=Red>chủ tiệm tạp hóa <color> nghĩ cách.")
			else
				Talk(1,"","Ta nhớ <color=Red>Thiên Tàm Đạo Bào<color> bị đánh rơi ở <color=Red>Hỏa Lang động<color>.")
			end
		elseif (UTask_wd == 20*256+80) and (HaveItem(68) == 1) then
			L20_prise()
		elseif (UTask_wd == 20*256+40) and (HaveItem(66) == 0) then		-- 任务中物品丢失的容错处理
			AddEventItem(66)
			Msg2Player("Tìm được 'Thiên Tàm Đạo bào bị rách'.")
			Talk(1,"","Ngươi nói đến tìm chủ tiệm tạp hóa sửa đạo bào, sao lại không mang theo đạo bào?")
		elseif (UTask_wd >= 20*256+40) and (UTask_wd < 30*256) then					--已经接到20级任务，尚未完成
			Talk(2,"","Không có Thiên Tàm Đạo Bào, ta lấy gì để làm sao chúc thọ Sư phụ?","Ta đến Tương Dương tìm tiệm tạp hóa nghĩ cách.")
		else
			Talk(1,"","Ta thấy võ công sư phụ ngày càng thâm hậu không thể lường được,cả đời ta học cũng không nổi.")
		end
	elseif (UTask_wd >= 70) then								--已经出师
		Talk(1,"","Sư phụ thường nói 'Hải nạp bách xuyên, hữu dung tắc đại, bích lập thiên nhẫn, vô dục tắc cương', ta muốn tặng câu này cho ngươi!")
	else
		Talk(1,"","Sư phụ đối với ta ân trọng như núi, yêu thương ta như cha mẹ ta!")
	end
end;

function L20_get_yes()
	Talk(1,"","Hay lắm! Xin đa tạ! Ta nhớ <color=Red>Thiên Tàm Đạo Bào<color> bị rơi <color=Red>Hỏa Lang động<color>.")
	SetTask(5, 20*256+20)
	AddNote("Gặp Đào Thạch Môn, nhận nhiệm vụ Đạo bào, đến Hỏa Lang Động tìm Thiên Tàm Đạo bào.")
	Msg2Player("Gặp Đào Thạch Môn, nhận nhiệm vụ Đạo bào, đến Hỏa Lang Động tìm Thiên Tàm Đạo bào.")
end;

function L20_get_no()
	Talk(1,"","Ta đành tự đi tìm thôi!.")
end;

function L20_prise()
	Talk(1,"","Quả nhiên sửa được rồi! Hay quá! Thật cảm ơn!")
	DelItem(68)
	SetRank(9)
	SetTask(5, 30*256)
--	AddMagic(159)
	add_wd(30)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng bạn! Bạn đã được thăng làm Thanh Tu Đạo Nhân! Học được Thất Tinh Trận!")
	AddNote("Trở về Phụ Mẫu điện, đem Thiên Tàm Đạo bào giao cho Đào Thạch Môn, hoàn thành nhiệm vụ Đạo bào. Được phong là Thanh Tu Đạo Nhân.")
end;
