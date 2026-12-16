--西南北区 成都府 路人14薛小妹对话  峨嵋派40级任务
--author: yuanlan	
--date: 2003/5/23
-- Update: Dan_Deng(2003-08-12)
-- 修改Dan_Deng 的错误：QBJ(2003-10-3)

function main(sel)
	UTask_em = GetTask(1)
	UTask_emsub01 = GetByte(GetTask(29),1)
	if (UTask_em == 40*256+50) then		-- 40级任务中
		if (UTask_emsub01 == 0) then
			Talk(5, "", "Vị đại tỷ này, ở cùng với muội, có phiền không? ", "Không tiện! Vì trên người muội có một mùi kỳ lạ,nên… ", "A! Tỷ ngửi được à? Muội dùng Linh Xạ Hương Nan, hương liệu này chỉ ở Tây Vực mới có!", "Thì ra là Linh Xạ Hương Nang! Thảo nào mùi thơm quyến rũ! Muội có thể bán cho ta túi Linh Xạ Hương Nang này được không? Ta đang cần để cứu người!", "Bán thì không bán! Nhưng muội nghe nói tiệm tạp hoá ở trong thành gần đây có một cây trâm bạc đẹp, tỷ lấy cây trâm đó đến đổi với ta")
			SetTask(29,SetByte(UTask_emsub01,1,1))			-- 设置task(29)第1个字节为1
--			SetTask(29, 2)	
			AddNote("Gặp Tiết Tiểu muội (383, 315) tìm được Linh Xạ Hương Nang, nhưng phải lấy Ngân Trâm đổi. ")
			Msg2Player("Tiết Tiểu muội xin đề nghị lấy Ngân Trâm để đổi lấy Linh Xạ Hương Nang ")
		elseif ((UTask_emsub01 == 1) and (HaveItem(63) == 1)) then
			Say("Trâm bạc này đẹp quá! Hương nang này đổi cho tỷ đây!", 1, "Tìm được Linh Xạ Hương Nang /get")
			DelItem(63)
			AddEventItem(166)
			SetTask(29,SetByte(UTask_emsub01,1,10))
--			SetTask(29, 2)
			AddNote("Nhận được Linh Xạ Hương Nang từ chỗ Tiết Tiểu muội ")
			Msg2Player("Tìm được Linh Xạ Hương Nang ")
		elseif (UTask_emsub01 == 10) and (HaveItem(166) == 0) then
			AddEventItem(166)
			Talk(1,"","Cầm lấy này! Hương Nang chưa lấy đã vội vàng chạy đi!")
		else
			Talk(1,"","Đại tỷ! Đừng có cản trở việc làm ăn của muội có được không?")
		end
	else
		Talk(1,"","Đại tỷ! Đừng có cản trở việc làm ăn của muội có được không?")
	end
end;

function get()
end;
