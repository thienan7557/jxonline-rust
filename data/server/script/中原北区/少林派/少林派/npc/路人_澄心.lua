-- 少林 路人NPC 澄心（50级任务）
-- by：Dan_Deng(2003-08-04)

function main()
	UTask_sl = GetTask(7)
	if (UTask_sl == 50*256+10)then		-- 50级任务进行中
		Talk(1,"","Ta biết một bí mật nhỏ về Trần Viễn sư huynh, nếu muốn biết thì mau mau làm con gà nướng cho ta ăn, ngày nào cũng ăn chay, thật chán chết đi được!")
		SetTask(7,50*256+20)
		AddNote("Trừng Tâm biết được bí mật của Trừng Viễn, nhưng phải hối lộ gà quay thì mới nói. ")
		Msg2Player("Trừng Tâm biết được bí mật của Trừng Viễn, nhưng phải hối lộ gà quay thì mới nói. ")
	elseif (UTask_sl == 50*256+20) then
		if (HaveItem(123) == 1) then
			Talk(1,"","Oh, gà nướng ngon quá đi! Ghé tai tới đây ta nói cho nghe bí mật: Năm xưa trước khi Trình Viễn sư huynh chết đã viết bốn số lên đất là: 4, 5, 3. Nhưng không ai hiểu được ý nghĩa đó là gì!")
			Msg2Player("Đem gà quay cho Trừng Tâm, được hắn chỉ: Năm xưa Trừng Viễn đã viết ra trên đất ba con số: 4, 5, 3. ")
			AddNote("Đem gà quay cho Trừng Tâm, được hắn chỉ: Năm xưa Trừng Viễn đã viết ra trên đất ba con số: 4, 5, 3. ")
			DelItem(123)
			SetTask(7,50*256+30)
		else
			Talk(1,"","Ta biết một bí mật nhỏ về Trần Viễn sư huynh, nếu muốn biết thì mau mau làm con gà nướng cho ta ăn, ngày nào cũng ăn chay, thật chán chết đi được!")
		end
	else							-- 常规对话
		Talk(1,"","Phương trượng nhu nhược quá, nếu cứ tiếp tục như vậy người Kim sẽ đè đầu cưỡi cổ chúng ta mà đi đó.")
	end
end;
