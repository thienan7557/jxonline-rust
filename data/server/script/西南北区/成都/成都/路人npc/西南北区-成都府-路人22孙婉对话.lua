--西南北区 成都府 路人22孙婉的对话
--author: yuanlan	
--date: 2003/3/10
-- Update: Dan_Deng(2003-08-13)

function main(sel)
	UTask_tm = GetTask(2);
	if (UTask_tm == 10*256+20) or (UTask_tm == 10*256+30) then						--唐门十级任务过程中
		Talk(5, "", "Thật là tức chết! Thật là lòng dạ thâm độc!", "Vị cô nương này có chuyện gì vậy?", "Vừa rồi ở trên đường có người cầm một túi đồ nói là Thiên y Vô Phòng Châm vô cùng hiếm, ta nghĩ đương nhiên rồi. Kết quả phải tốn 10 lưọng bạc mới mua được. Về đến mở ra xem, ở trong bao là những cây kim nhỏ xíu đen thủi đen thui, không dùng để thêu được. Ngươi nói xem có đáng giận không?", " (Chính là Ma Vũ Châm mà ta muốn tìm, may mà người lấy được) . Cô nương không dùng được, chi bằng nhượng lại cho ta!", "Châm này ta phải tốn 10 lượng bạc mới mua được, làm sao mà tuỳ tiện cho ngươi được! Nếu ngươi muốn đổi thì phải lấy nhẫn mã não đến đổi lấy châm.")
		SetTask(2, 10*256+40)
		if Msg2Note then Msg2Note("Tôn Uyển yêu câu bạn dùng chiếc nhẫn Mã Não đến đổi Ma Vũ Châm ") else Msg2Player("Tôn Uyển yêu câu bạn dùng chiếc nhẫn Mã Não đến đổi Ma Vũ Châm ") end -- T2-hub-fix: Msg2Note chưa có trong engine/C++ gốc, gửi qua Msg2Player (xem BAO_CAO)
		AddNote("Tìm được Tôn Uyển (394, 323) , biết được tông tích của Ma Vũ Châm, nhưng cần phải dùng nhẫn Mã não đổi. ")
	elseif ((UTask_tm == 10*256+40) and ( HaveItem(165) == 1)) then				--有玛瑙戒指
		Talk(1,"","A! Nhẫn mã não đẹp quá! Bao kim thêu này ngươi cầm đi.")
		DelItem(165)
		AddEventItem(36)
		Msg2Player("Tìm được Ma Vũ Châm. ")
		SetTask(2, 10*256+80)
		AddNote("Đem nhẫn Mã não tặng cho Tôn Uyển sẽ được Ma Vũ Châm ")
	elseif ((UTask_tm == 10*256+80) and (HaveItem(36) == 0)) then		-- 道具丢了
		AddEventItem(36)
		Talk(1,"","Người kia! Ngươi đánh rơi bao kim này! Gọi ngươi cũng không quan tâm! Trả lại cho ngươi đây! Lần này đừng làm rơi nữa!")
	else
		Talk(1,"","Lạc Phách Tử Đệ: ồ,ngươimuốn xem bảo bối của ta hả? Ta nhìn ngươithì biết ngươilà người không biết xem hàng hoá.")
	end
end;
