--description: 中原北区 汴京府 路人13张寡妇对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)

function main(sel)
--	UTask_tr = GetTask(4)		--没必要理会大任务状态
--	if (UTask_tr == 62) then
	UTask_trsub60 = GetByte(GetTask(28),1)
	if (UTask_trsub60 == 1) and (HaveItem(63) == 1) then
		Talk(2, "", " Đây là Ngân trâm của Khúc Thợ rèn trong thành nhờ ta đưa cho cô, ông ta có tình ý với cô, chỉ là không đủ dũng cảm để tỏ bày, không biết cô.....", "Thật ra, ta đã có cảm tình với huynh ấy, nhưng là một quả phụ, làm sao mở miệng được chứ? Túi Hương Nang này tự tay ta làm, phiền ngươi đưa cho ông ta, chính là tín vật này!")
		DelItem(63)
		AddEventItem(64)
		SetTask(28, SetByte(GetTask(28),1,2))
		AddNote("Đoán đúng tất cả những câu đố của tôn tú tài, được tặng cho cây đaođoản thủy ")
		Msg2Player("Nhận được một túi hương ")
	elseif (UTask_trsub60 == 2) and (HaveItem(64) == 0) then
		AddEventItem(64)
		Talk(1,"","Ngươi đó! Tại sao túi hương không lấy và người cũng không thấy?")
	elseif (UTask_trsub60 >= 2) then 
		Talk(1,"","Đa tạ ngươi đã se duyên giữa ta và lão Khúc! Nếu không ta chắc phải sống cô đơn tới chết! ")
	else
		if (random(0,1) == 0) then
			Talk(1,"","Năm trước, chồng ta bị bệnh đã chết, ta sống cô độc một mình đến nay!")
		else
			Talk(1,"","Phía Bắc thành có Phương lão thái bị mất chồng, sống cô độc đã 30 năm rồi! Thật là đáng thương!")
		end
	end
end;
