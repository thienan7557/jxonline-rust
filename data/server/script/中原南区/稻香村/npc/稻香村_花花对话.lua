--description: 新手村_花花
--author: wangzg	
--date: 2003/7/22
--73	UTask_world45
--update 2003/7/28 yuanlan
-- Update: Dan_Deng(2003-08-07)

function main()
	UTask_world45=GetTask(73)
	if (UTask_world45 == 0) then		-- 任务启动
		Say("Ngươi có thấy Tiểu Long em ta không? Ta nhờ nó đi mua kẹo, đợi mãi không thấy nó về, đến đó tìm cũng không thấy, ta lo lắng muốn chết! ", 2, "Ta giúp ngươi tìm /yes", "Ta giúp ngươi không được /no")
	elseif (UTask_world45 == 1) then
		Talk(1,"","Phiền ngươi giúp ta tìm xem!")
	elseif (UTask_world45 >= 10) then
		Talk(1,"","Cám ơn ngươi đã tìm được em ta.")
	else				-- 非任务对话
		Talk(1,"","Tiểu Long em ta rất là tinh nghịch!")
	end	
end

function yes()
	Talk(1,"","Đã làm phiền ngươi! ")
	SetTask(73,1)
	AddNote("Nhận nhiệm vụ: Giúp Hoa Hoa tìm em trai tiểu Long. ")
	Msg2Player("Nhận nhiệm vụ: Giúp Hoa Hoa tìm em trai tiểu Long. ")
end

function no()
end
