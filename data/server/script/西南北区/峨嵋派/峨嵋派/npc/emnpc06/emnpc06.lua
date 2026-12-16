--description: 峨嵋派妙尘
--author: yuanlan	
--date: 2003/3/4
-- Update: Dan_Deng(2003-08-12)

Include("\\script\\global\\repute_head.lua")

function main()
	UTask_em = GetTask(1);
	Uworld36 = GetByte(GetTask(36),1)
	if (Uworld36 == 70) then		-- 入门任务进行中
		if (HaveItem(17) == 0) then		--拿到白玉如意之前
			Talk(1,"","Muội chưa lấy được <color=Red>Bạch Ngọc Như ý<color>!")
		else									--拿到白玉如意之后
			Uworld36_prise()
		end
--	elseif (UTask_em < 6) then 							--尚未完成前三关
--		Talk(1,"","妙尘：要想加入本派，必须先通过茶琴书的考验，你都做到了吗？")
--	elseif (UTask_em == 6) then 							--尚未完成前三关
--		Talk(1,"","妙尘：你已通过茶琴书的考验，接下来你去找<color=Red>谢云萝<color>师妹吧，她就在半山腰的<color=Red>钻天坡入口<color>处。")
	elseif (GetFaction() == "峨嵋派") then   				--已经入门，尚未出师
		Talk(1,"","Sư muội cẩn thận! Toàn Thiên Phá vô cùng nguy hiểm!")
	elseif (UTask_em == 70) then   						--已经出师
		Talk(1,"","Sư muội, phải hạ sơn sao? Tỷ muội ta sẽ rất nhớ muội!")
	else
		Talk(1,"","Toàn Thiên Phá là nơi nguy hiểm, xin thí chủ đừng mạo hiểm!")
	end
end;

function Uworld36_prise()
	DelItem(17)
	Uworld36 = SetByte(GetTask(36),1,127)
	i = ReturnRepute(30,19,3)		-- 缺省声望，最大无损耗等级，每级递减
	SetTask(36,Uworld36)
	AddRepute(i)		-- 加声望
	AddNote("Đưa cho Diệu Trần Bạch Ngọc như ý, hoàn thành nhiệm vụ, trở thành Ký Danh đệ tử của Nga Mi phái ")
	Msg2Player("Đưa cho Diệu Trần Bạch Ngọc như ý, hoàn thành nhiệm vụ, trở thành Ký Danh đệ tử của Nga Mi phái, thanh thế giang hồ được tăng "..i.."điểm.")
	Talk(1,"","Chúc mừng muội nhận được Bạch Ngọc Như ý, thuận lợi qua được 4 ải thử thách của tỷ muội ta. Từ nay muội đã là đệ tử của bổn phái! Về sau hoan nghênh muội đến Nga Mi du ngoạn!")
end
