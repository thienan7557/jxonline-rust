--description: 天王帮左使古柏　天王30级任务
--author: yuanlan	
--date: 2003/4/25
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-16)

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_tw = GetTask(3)
	if (GetSeries() == 0) and (GetFaction() == "天王帮") then
		if ((UTask_tw == 30*256) and (GetLevel() >= 30) and (GetFaction() == "天王帮")) then
			Say("Thật xui xẻo! Hôm qua ta đi ngang qua <color=Red>Yến Tử động<color>, đã làm rơi mất <color=Red>Thiên Vương lệnh<color>. Đó là tín vật của bổn bang. Nếu không tìm lại được….Hầy!..", 2, "Giúp tìm Thiên Vương lệnh /L30_get_yes", "Ta không quan tâm!/L30_get_no")
		elseif (UTask_tw == 30*256+20) and (HaveItem(145) == 1 ) then
			L30_prise()
		elseif (UTask_tw > 30*256) and (UTask_tw < 40*256) then					--已经接到30级任务，尚未完成
			Talk(1,"","<color=Red>Thiên Vương lệnh<color> mất ở <color=Red>Yến Tử động<color>. Nếu ngươi tìm lại được, ta sẽ phong ngươi là Chưởng Đà Đầu Lĩnh.")
		elseif (UTask_tw >= 40*256) then					--已经完成30级任务，尚未出师
			Talk(1,"","Hảo huynh đệ! Ngươi đã giúp ta một việc lớn rồi!")
		else
			Talk(1,"","Chúng ta bắc kháng Kim binh, Nam phòng Triệu Tống, hai bên đều tác chiến thật không dễ dàng gì ")
		end
	elseif (UTask_tw >= 70*256) then							--已经出师
		Talk(1,"","Xuất sư rồi đừng quên thường xuyên trở về thăm các huynh đệ nhé!")
	else
		Talk(1,"","Đừng coi thường bang chủ là một nữ nhi.Cô ta xử lý các việc trong bang tất cả đều đâu ra đó, thưởng phạt phân minh, trong lòng mọi người đều rất kính trọng cô ta.")
	end
end;

function L30_get_yes()
	Talk(1,"","<color=Red>Thiên Vương lệnh<color> mất ở <color=Red>Yến Tử động<color>. Nếu ngươi tìm lại được, ta sẽ phong ngươi là Chưởng Đà Đầu Lĩnh.")
	SetTask(3, 30*256+20)
	AddNote("Tại cửa Tây Thiên điện, tiếp nhận nhiệm vụ <color=red>Thiên Vương lệnh<color>, đi đến Yến Tử động tìm Thiên Vương lệnh ")
	Msg2Player("Tại cửa Tây Thiên điện tiếp nhận nhiệm vụ Thiên Vương lệnh, đi đến Yến Tử động tìm Thiên Vương lệnh ")
end;

function L30_get_no()
end;

function L30_prise()
	Talk(1,"","Thì ra Thiên Vương Lệnh đã bị bọn cướp ở Yến Tử động trộm mất, may là tìm lại được, nếu không sẽ bị bang chủ quở trách. Ngươi thật đã giúp ta một việc lớn. Bổn sứ nói lời sẽ giữ lấy lời, nhất định sẽ phong ngươi làm Chưởng Đá Đầu Lĩnh.")
	DelItem(145)
	SetRank(46)
	SetTask(3, 40*256)
--	AddMagic(37)
--	AddMagic(35)
--	AddMagic(31)
	add_tw(40)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Mang Thiên Vương lệnh giao cho Cổ Bách, hoàn thành nhiệm vụ Thiên Vương lệnh. Được phong là: Chưởng Đà Đầu Lĩnh. Học được Bát Phong Trảm, Dương Quan Tam Điệp, Hàng Vân Quyết. ")
	AddNote("Trở lại đảo Thiên Vương mang Thiên Vương lệnh giao cho Cổ Bách, hoàn thành nhiệm vụ, được phong là: Chưởng Đà Đầu Lĩnh ")
end;
