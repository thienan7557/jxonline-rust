--description: 峨嵋派妙隐相公
--author: yuanlan	
--date: 2003/3/4
-- Update: Dan_Deng(2003-08-12)
-- T2-sects: cắt Include/hook sự kiện xuân 2008 findnpctask (allbrother_0801_*, cần GetLocalDate chưa cài)
function main()
	UTask_em = GetTask(1);
	if (UTask_em == 10*256+20) then					--接到10级任务
		if (HaveItem(19) == 1) then
			Talk(1,"","Ta chờ tin mừng của muội! ")
		else
			Talk(3, "L10_step1", "Diệu ẩn sư tỷ đã cho muội biết chuyện của đại ca, ta sẽ nghĩ cách giúp hàn gương lại. Đại ca hãy đưa nửa mảnh gương kia đưa cho ta được không? ", "Vậy ta trông chờ vào muội, muội dự định làm gì?", "Muội đến tìm Thợ rèn ở Thành Đô xem có cách gì không?")
		end
	elseif (UTask_em == 10*256+60) then 					--铜镜已补好
		Talk(2, "", "Đại ca! Xem đi! Muội đã sửa gương đồng xong! ", "Tốt lắm! Hãy đưa gương đồng cho nương tử của ta! ")
	elseif (UTask_em == 10*256+70) and (HaveItem(20) == 1) then		--任务最后一步
		Talk(2, "", "Đại ca! Diệu ẩn sư tỷ nhờ muội mang mảnh gương này trao cho huynh. Nhắn nhủ huynh có bằng lòng đợi tỷ 3 năm không? 3 năm sau tỷ sẽ trở về bên huynh.", "Phiền ngươi nhắn với nương tử ta, dù phải đợi bao lâu ta cũng đợi nàng về!")
		DelItem(20)
		SetTask(1, 10*256+80)
		AddNote("Mang gương đồng giao cho tướng công của Diệu ẩn và chuyển những tâm huyết của huynh ấy đến Diệu ẩn sư tỷ ")
		Msg2Player("Mang gương đồng giao cho tướng công của Diệu ẩn và chuyển những tâm huyết của huynh ấy đến Diệu ẩn sư tỷ ")
	elseif (UTask_em >= 10*256+80) then 					--任务完成后的对话
		Talk(1,"","Bao lâu ta cũng đợi nàng về!")
	else
		Talk(1,"","Vợ chồng ta đến bao giờ mới được gặp nhau?")
	end
end;

function L10_step1()
	AddEventItem(19)
--	SetTask(1, 14)
	AddNote("Tìm được Tướng công của Diệu ẩn ở dưới núi, và nhận được nửa tấm gương đồng bên phải. ")
	Msg2Player("Tìm được Tướng công của Diệu ẩn ở dưới núi, và nhận được nửa tấm gương đồng bên phải. ")
end;
