-- 翠烟门 翠烟门弟子2 入门任务
-- by：Dan_Deng(2003-07-25)

Include("\\script\\global\\repute_head.lua")

function main()
	UTask_cy = GetTask(6)
	Uworld36 = GetByte(GetTask(36),2)
	if (Uworld36 == 10) then		--入门任务
		if (HaveItem(106) == 1) then
			enroll_prise()
		else
			Say("Không có <color=Red>Hoa Tình<color>, không thể vượt qua Hoa Khôi trận. Tỷ thật sự muốn qua trận?",2,"Lần này ta không có chuẩn bị tốt /U36_uncompleted","Ta tiếp tục xông trận /no")
		end
	elseif (GetFaction() == "翠烟门") then			-- 本门弟子
		Say("Sư muội luyện công trong Hoa Khôi trận? Có muốn rời khỏi Hoa Khôi trận không?",2,"Được, đa tạ tỷ tỷ /U36_leave","Không cần, ta còn phải tiếp tục luyện công /no")
	elseif (UTask_cy == 70*256) then			-- 已出师
		Talk(1,"","Thì ra là Sư tỷ, lâu quá không gặp!")
	else
		Talk(1,"","Hoan nghênh đến Thúy Yên môn.")
	end
end;

function enroll_prise()
	Talk(1,"U36_leave","Chúc mừng! Bạn đã vượt qua thử thách của Bổn phái, từ bây giờ chúng ta là tỷ muội tốt! ")
	DelItem(106)			-- 情花
	i = ReturnRepute(20,29,5)		-- 缺省声望，最大无损耗等级，每级递减
	AddRepute(i)
	Uworld36 = SetByte(GetTask(36),2,127)
	SetTask(36,Uworld36)
	AddNote("Hoàn thành nhiệm vụ Hoa Khôi trận, trở thành <color=Red>Ký Danh đệ tử<color> của Thúy Yên môn ")
	Msg2Player("Hoàn thành nhiệm vụ Hoa Khôi trận, trở thành Ký Danh đệ tử của Thúy Yên môn ")
end;

function U36_uncompleted()
	Talk(1,"U36_leave","Hoan nghênh tỷ muội xông trận bất cứ lúc nào!")
end

function U36_leave()
--	SetPos(304,1498)
	SetPos(340,1456)
end

function no()
end
