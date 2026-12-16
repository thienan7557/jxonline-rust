--description: 天王帮孙道领　天王入门任务
--author: yuanlan	
--date: 2003/4/24
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-16)

Include("\\script\\global\\repute_head.lua")

function main()
	UTask_tw = GetTask(3)
	Uworld38 = GetByte(GetTask(38),1)
	if (Uworld38 == 0) and (GetFaction() ~= "天王帮") and (GetLevel() >= 10) then			-- 记名弟子任务启动
		Say("Muốn trở thành đệ tử chính thức của bổn bang phải cùng nhau ra sức kháng Tống chống Kim, bọn ta đương nhiên là hoan nghênh vô điệu kiện, chỉ cần ngươiđem một vò rượu về cho mọi người cùng uống, cùng chúc mừng, coi như ngươiđã được nhập môn", 2, "Tiếp nhận nhiệm vụ /Uworld38_get_yes", "Vậy thôi đi/no")
	elseif (Uworld38 == 80) and (HaveItem(90) == 1) then					-- 有蓬莱春，任务完成
		Uworld38_prise()
--	elseif (UTask_tw == 5*256+80) then		-- 为天王任务变量被意外改变容错
--		if (GetSeries() == 0) and (GetFaction() == "天王帮") then	-- 如果是天王帮人，则置为刚入帮，否则清零
--			SetTask(3,10*256)
--		else
--			SetTask(3,0)
--		end
	elseif (Uworld38 >= 20) and (Uworld38 < 127) then		-- 入门任务进行中
		Talk(1,"","Mỗi lần nghĩ đến rượu 'Bồng lai xuân' là con sâu rượu trong người ta lại bắt đầu cấu xé ")
	elseif (GetFaction() == "天王帮") then   				--已经入门，尚未出师
		Talk(1,"","Hảo huynh đệ! Có rảnh chúng ta cùng uống vài ly!")
	elseif (UTask_tw ==70*256) then 					--本门出师，非门派内状态
		Talk(2,"","Không sao cả, mọi người cùng uống nào ","Anh ta,,, rốt cuộc đã say hay là lần trước còn chưa tỉnh chứ? ")
	else
		Talk(1,"","Nghe nói quán rược ở <color=Red>Ba Lăng huyện<color> có bán một loại rượu gọi là <color=Red>Bồng Lai Xuân<color>,đây quả là loại rượu tiên phẩm, chỉ nghĩ đến là muốn uống ngay!")
	end
end

function Uworld38_get_yes()
	Talk(1,"","Nghe nói quán rược ở <color=Red>Ba Lăng huyện<color> có bán một loại rượu gọi là <color=Red>Bồng Lai Xuân<color>,đây quả là loại rượu tiên phẩm, chỉ nghĩ đến là muốn uống ngay!")
	Uworld38 = SetByte(GetTask(38),1,20)
	SetTask(38,Uworld38)
	AddNote("Tại cửa vào Thuỷ trại ở phía Nam gặp Tôn Đạo Lĩnh, nhận<color=red>nhiệm vụ Ký danh đệ tử<color>, đến huyện Ba Lăng mua rượu'Liên Lai Xuân'. ")
	Msg2Player("Tại cửa vào Thuỷ trại ở phía Nam gặp Tôn Đạo Lĩnh, nhận nhiệm vụ Ký danh đệ tử, đến huyện Ba Lăng mua rượu'Liên Lai Xuân'. ")
end;

function Uworld38_prise()
	Talk(1,"","Bồng Lai Xuân! Quả thật là hảo tửu! Vừa mở nắp ra đã ngửi thấy mùi thơm ngào ngạt! Xem ra ngươicũng là một người có khí phách, mọi người cùng nhau lưu lạc giang hồ nào!")
	DelItem(90)
	Uworld38 = SetByte(GetTask(38),1,127)
	SetTask(38,Uworld38)
	i = ReturnRepute(15,19,2)		-- 缺省声望，最大无损耗等级，每级递减
	AddRepute(i)
	AddNote("Về đến Thiên Vương đảo, đem Liên Lai Xuân giao cho Tôn Đạo Lĩnh, hoàn thành nhiệm vụ Ký danh đệ tử. ")
	Msg2Player("Về đến Thiên Vương đảo, đem Liên Lai Xuân giao cho Tôn Đạo Lĩnh, hoàn thành nhiệm vụ Ký danh đệ tử, Danh vọng của bạn tăng thêm. "..i.."điểm.")
end;

function no()
end;
