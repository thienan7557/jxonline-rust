--description: 天王帮老渔翁
--author: yuanlan
--date: 2003/4/28
-- Update: Dan_Deng(2003-08-16)

function main()
	UTask_tw = GetTask(3)
	if (UTask_tw == 40*256+50) then 		--40级任务
		UTask_tw40sub = GetTask(14)
		if (UTask_tw40sub == 0) then		-- 子任务启动
			Talk(4,"","Lão đại gia, đây là Lục Thủ Quy người câu được à?","Đúng! Hôm nay thật may mắn! Đây không phải là chuyện có thể dễ dàng gặpđâu!","Tại hạ đang cần dùng nó để làm thuốc giải cứu người, lão có thể để lại nó cho ta không?","Ta hôm nay mang mồi câu tới hình như là không đủ, ngươicó thể tìm cho ta vài con giun thì ta sẽ tặng nó cho ngươi!")
			AddNote("Tiếp nhận nhiệm vụ tìm giun đất về đổi rùa Lục Mão ")
			Msg2Player("Tìm mấy con giun đất về cho Lão Ngư ông mới có thể đổi được rùa Lục Mão ")
			SetTask(14,1)
		elseif (UTask_tw40sub == 9) and (HaveItem(150) == 1) then
			Talk(3, "", "Thế nào? Đã có giun chưa?", "Lão đại gia! Người xem đây đã đủ chưa?", "Tốt! Lục Thủ Quy này tặng cho ngươi!")
			DelItem(150)
			AddEventItem(94)
			Msg2Player("Tìm được rùa Lục Mão ")
			SetTask(14,10)
			AddNote("Đem con giun đất tặng cho Điếu Ngư ông để được rùa Lục Mão ")
		elseif (UTask_tw40sub >= 10) then
			if (HaveItem(94) == 0) then
				AddEventItem(94)
				Talk(2,"","Lão đại gia! Lục Thủ Quy ông tặng cho ta,ta làm mất rồi!","ái! Ngươi sao mà tốtsốm thế! Ta mới vừa câu được một con, ngươicầm đi cứu người!")
			else
				Talk(1,"","Lão Hán ta mỗi ngày đều câu ở đây, cá ở đây đều biết ta")
			end
		else
			if (UTask_tw40sub ~= 0) and (UTask_tw40sub ~= 1) and (UTask_tw40sub ~= 3) and (UTask_tw40sub ~= 5) and (UTask_tw40sub ~= 7) and (UTask_tw40sub ~= 9) and (UTask_tw40sub ~= 10) then
				SetTask(14,0)
				Talk(1,"","Tiểu tử! Xem khí sắc của ngươi không tốt lắm. Trước hết hãy ngồi xuống nghỉ ngơi một chút,có gì từ từ mà nói. ")
			else
				Talk(1,"","Tìm cho ta mấy con giun đất, thì ta sẽ cho ngươi Lục Thủ Quy. ")
			end
		end
	else
		if (random(0,1) == 0) then
			Talk(1,"","Nhè nhẹ! Đừng làm động cá của ta! ")
		else
			Talk(1,"","Lão Hán ta mỗi ngày đều câu ở đây, cá ở đây đều biết ta")
		end
	end
end;
