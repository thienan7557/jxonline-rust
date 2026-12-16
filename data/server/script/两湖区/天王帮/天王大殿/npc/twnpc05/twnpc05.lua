--description: 天王帮天护法路云远 天王帮40级任务
--author: yuanlan	
--date: 2003/4/26
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
--Dan_Deng(2003-07-25), 加入重返门派任务
-- Update: Dan_Deng(2003-08-16)
-- Update: Dan_Deng(2003-09-21)重新设计重返门派与镇派绝学相关（取消与此脚本相关部份）

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_tw = GetTask(3)
	if (GetSeries() == 0) and (GetFaction() == "天王帮") then
		if (UTask_tw == 40*256) and (GetLevel() >= 40) then
			Talk(2, "L40_get", "Lộ lão hộ pháp, nhìn vẻ mặt của người dường như có chuyện gì buồn rầu?", "Đệ tử ta Ngô Cương Thích mới vừa rồi ở bên hồ không cẩn thận đã bị rắn Xích Luyện cắn, bây giờ tính mạng như ngàn cân treo sợi tóc. Chất độc đã lang đến lục phủ ngũ tạng rồi, không thể làm gì được. Nghe nói <color=Red>Ngô Thần Y<color> ở <color=Red>Ba Lăng huyện<color> có thể cứu được! Ngươi....")
		elseif (UTask_tw == 40*256+50) and (HaveItem(93) == 1) and (HaveItem(94) == 1) then
			L40_prise()
		elseif (UTask_tw > 40*256+20) and (UTask_tw < 50*256) then					--已经接到40级任务，尚未完成
			Talk(1,"","Xin được thuốc giải rồi à?")
		elseif (UTask_tw >= 50*256) then					--已经完成40级任务，尚未出师
			Talk(1,"","Ngươi không những giỏi võ công mà tâm tính lại còn rất tốt! Ta thích ngươiđó!")
		else										--尚未接40级任务
			Talk(1,"","Đúng là Trường Giang sóng sau xô sóng trước, những lão gia như chúng ta không phục cũng không được!")
		end
	elseif (UTask_tw >= 70*256) then							--已经出师
		Talk(1,"","Thời thế tạo anh hùng, ngày nay anh hùngđã tề tụ, người tài có nhiều, mong ngươi sau nay có thể làm được một việc gì đó kinh thiên động địa, để vang danh thiên hạ ")
	else
		Talk(1,"","Bổn bang Nam kháng Triệu Tống, Bắc chống Kim binh. Dương bang chủ thân là nữ nhi mà lại lãnh đạo bang chúng ta có được một cơ đồ lớn như hôm nay quả thật là không đơn giản!")
	end
end;

function L40_get()
	Say("Ngươi có thể đến Ba Lăng huyện tìm <color=Red>Ngô Thần y<color> xin thuốc giải không?", 2, "Thuộc hạ đồng ý /L40_get_yes", "Thuộc hạ có việc khác /L40_get_no")
end;

function L40_get_yes()
	Talk(1,"","Tốt lắm! Mau đi mau về!")
	SetTask(3, 40*256+20)
	SetTask(14,0)
	AddNote("Tại Thiên Vương đại điện gặp Lộ Vân Viễn tiếp nhận <color=red>nhiệm vụ đi tìm thuốc giải<color>, đi đến Ba Lăng huyện tìm Ngô Thần y xin thuốc. ")
	Msg2Player("Tại Thiên Vương đại điện gặp Lộ Vân Viễn tiếp nhận nhiệm vụ đi tìm thuốc giải, đi đến Ba Lăng huyện tìm Ngô Thần y xin thuốc. ")
end;

function L40_get_no()
end;

function L40_prise()
	Talk(1,"","Tốt quá! Có những dược liệu này thì Ngô Cương sẽ được cứu! Thật không biết phải cảm ơn ngươi thế nào đây?!")
	DelItem(93)
	DelItem(94)
	SetRank(47)
	SetTask(3, 50*256)
--	AddMagic(40)
	add_tw(50)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Mang hai vị thuốc giao cho Lộ Vân Viễn, hoàn thành nhiệm vụ, được phong làm Thuỷ Đạo thống lĩnh. Học được: Đoạn Hồn Thích ")
	AddNote("Quay về đại điện Thiên Vương mang hai vị thuốc giao cho Lộ Vân Viễn, hoàn thành nhiệm vụ. Được phong là: Thuỷ Đạo thống lĩnh ")
end;
