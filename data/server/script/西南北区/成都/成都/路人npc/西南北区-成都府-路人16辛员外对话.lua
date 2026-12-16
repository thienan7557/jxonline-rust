--西南北区 成都府 路人16辛员外对话 峨嵋派40级任务
--author: yuanlan	
--date: 2003/5/23
-- Update: Dan_Deng(2003-08-12)

function main(sel)
	UTask_em = GetTask(1);
	if (UTask_em == 40*256+50) then 		
		UTask_emsub03 = GetByte(GetTask(29),3)
		if (UTask_emsub03 == 0) then 
			Say("Tại hạ bình sinh rất thích kết giao bằng hữu với hiệp khách giang hồ, các bằng hữu tặng cho ta ngoại hiệu là 'Trại Mạnh Thường' quả là quá khen. Nhưng gần đây có người coi tại hạ chỉ là hư danh, trong lòng tại hạ vô cùng tức giận. ", 2, "Xin hỏi /L40_V3_Q1", "Ta còn có việc khác. /no")
		elseif (UTask_emsub03 == 3) then 
			L40_V3_Q1()
		elseif (UTask_emsub03 == 5) then 
			L40_V3_Q2()
		elseif ((UTask_emsub03 == 10) and (HaveItem(168) == 0)) then
			AddEventItem(168)
			Talk(1,"","Nữ hiệp đừng khách khí, người đang cần thiết thì hãy lấy đi")
		else
			Talk(1,"","Có thể kết giao bằng hữu với nữ hiệp như thế này thì thật hạng phúc cho Tân mỗ.")
		end
	else
		Talk(1,"","Tại hạ bình sinh rất thích kết giao bằng hữu với hiệp khách giang hồ, các bằng hữu tặng cho ta ngoại hiệu là 'Trại Mạnh Thường' quả là quá khen.")
	end
end;

function no()
	Talk(1,"","Vậy tại hạ không làm phiền nữa hiệp nữa!")
end;

function L40_V3_Q1()
	Say("Mạnh Thường Quân là người nước nào nhỉ?", 4, "Sở quốc /f1", "Tề quốc /L40_V3_Q2", "Triệu quốc /f1", "Ngụy quốc /f1")
end;

function f1()
	Talk(1,"","Hình như là không phải? Lần trước ta cũng nói như thế này bị người khác cười. ")
	SetTask(29, SetByte(GetTask(29),3,3))
end;

function L40_V3_Q2()
	Say("Oa! Thì ra là người nước Tề. Thời Chiến Quốc có 4 danh nhân: Mạnh Thường Quân, Tín Lăng Vương và Bình Nguyên Quân. Còn một người nữa là ai nhỉ?", 4, "Long Dương Quân /f2", "Tịnh Quách Quân /f2", "Xuân Thân Quân /L40_V3_prise", "Thiếu Nguyên Quân /f2")
end;

function f2()
	Talk(1,"","Hình như không đúng! Ta chưa nghe qua bao giờ!")
	SetTask(29, SetByte(GetTask(29),3,5))
end;

function L40_V3_prise()
	Talk(4, "select", "Đúng rồi! Sao ta lại không nghĩ ra nhỉ? Nghe nói năm xưa nhà Mạnh Thường Quân có 3000 thực khách, ta tuy không có khí phách như thế, nhưng rất thích kết giao bằng hữu với nữ hiệp như thế này! Nữ hiệp có cần ta giúp đỡ gì không?", "Ta đang tìm Bích Tỷ Giới Chỉ ", "Sao không nói sớm! Ta có một chiếc Bích Tỷ Giới Chỉ đây! Tặng cho nữ hiệp!", "Đa tạ Viên ngoại! ")
end;

function select()
	AddEventItem(168)
	Msg2Player("Tìm được nhẫn Mã não ")
	SetTask(29, SetByte(GetTask(29),3,10))
	AddNote("ở chỗ Tân viên ngoại tại Thành Đô tìm được nhẫn Mã não. ")
end;
