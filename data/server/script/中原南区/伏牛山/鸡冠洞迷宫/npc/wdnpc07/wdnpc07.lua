--description: 武当派润娘　武当40级任务
--author: yuanlan	
--date: 2003/5/15
-- Update: Dan_Deng(2003-08-17)
-- T2-rest: cắt Include/hook sự kiện xuân 2008 findnpctask (allbrother_0801_*, cần GetLocalDate chưa cài)
function main()
	UTask_wd = GetTask(5);
	if (UTask_wd == 40*256+40) and (HaveItem(163) == 1) then		-- 已经打败老虎
		Talk(2, "L40_step", "ồ! Võ công của Võ Đang phái quả nhiên quả nhiên bất phàm! Ngay cả những đệ tử cao thủ của ta cũng đều bị hắn đánh bại. Đạo Nhất lão nhi là gì của ngươi?", " Đạo Nhất Chân Nhân là tôn sư của tại hạ, ông ấy sai tôi giao bức thư này đến cho người!")
	elseif (UTask_wd == 40*256+20) then
		Talk(1,""," Đã nhìn thấy 5 con Bạch Hổ chưa? Có bản lĩnh thì hãy đánh bại chúng trước đã rồi mới đến nói chuyện với ta! ")
		AddNote("Tại động Kê Quán ở Phục Ngưu sơn, tìm Nhuận Nương. Phải đánh bại năm con Bạch Ngọc Hổ ")
		Msg2Player("Tại động Kê Quán ở Phục Ngưu sơn, tìm Nhuận Nương. Phải đánh bại năm con Bạch Ngọc Hổ ")
	elseif (UTask_wd == 40*256+60) and (HaveItem(164) == 0) then						--已经打败五虎，尚未拿到回信
		Talk(1,"","Thư hồi âm của ta đã để trong hang động này, ngươi có bản lĩnh thì hãy vào đó mà lấy!")
	elseif (UTask_wd >= 40*256+60) then						--拿到回信后
		Talk(1,"","Thì ra hắn cũng biết xin lỗi ta! Sớm hơn một chút có phải hay hơn không!")
	else
		Talk(1,"","Ngươi là ai? Dám xông vào trong động này, thật không biết sống chết là gì!")
	end
end;

function L40_step()
	Talk(1,"","Đạo Nhất thật biết dạy đệ tử! Thư đâu! Đưa ta xem! Thì ra là hắn xin lỗi ta! Sớm biết như biết như vậy, hà tất khi xưa! Ngươi là đệ tử của ông ta thì ta cũng không làm khó ngươi. Ta cũng có một phong thư muốn nhờ ngươi mang về cho ông ấy. Thư ")
	DelItem(163)
	SetTask(5, 40*256+60)
	AddNote("Sau khi đánh bại năm con Bạch Ngọc Hổ. Mới biết là thư hồi âm đã bị Nhuận Nương giấu trong động ")
	Msg2Player("Thư hồi âm đã bị Nhuận Nương giấu trong động, tìm nó về giao cho chưởng môn ")
end;
