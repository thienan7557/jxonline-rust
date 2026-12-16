--description: 峨嵋派秦倚风
--author: yuanlan	
--date: 2003/3/3
-- Update: Dan_Deng(2003-08-12)

function main()
	UTask_em = GetTask(1);
	Uworld36 = GetByte(GetTask(36),1)
	if (Uworld36 == 20) then					--入门任务
		Msg2Player("Tiếp nhận thử thách thứ hai của Tần ỷ Phong đó là trả lời 3 câu hỏi về 'Nhạc' ")
		Say("Muội có biết cầm kỳ thi họa? Để ta thử muội xem sao! Muội có biết ca khúc nào sau đây phải dùng đàn Tỳ Bà để diễn tấu?", 3, "Tô Vũ Mục Dương /False4", "Cao Sơn Lưu Thủy /False4", "Thập Diện Mai Phục /True4")
	elseif (Uworld36 == 40) then 					--入门任务：已完成前两关
		Talk(1,"","Xem ra muội chỉ là một kẻ tầm thường. Nhưng để Sư muội <color=Red>Hà Linh Phiêu<color> thử muội xem sao! Cô ta đang ở <color=Red>Bán Sơn Phá <color>!")
--	elseif ((UTask_em > 5*256) and (UTask_em < 10*256)) then 					--尚未入门
--		Talk(1,"","秦倚风：要想加入本派，必须先通过茶琴书的考验，然后再闯钻天坡得到白玉如意，你都做到了吗？")
	elseif (GetFaction() == "峨嵋派") then   				--已经入门，尚未出师
		Talk(1,"","Sư muội! Rảnh rỗi ta cùng trao đổi cầm nghệ!")
	else							-- 其它对话
		Talk(1,"","Muốn gửi gắm tâm sự vào ngón đàn Dao Cầm. Thiếu khách tri âm, huyền đoạn có mấy ai nghe?")
	end
end;

function False4()
	Say("Không đúng!", 3, "Tô Vũ Mục Dương /False4", "Cao Sơn Lưu Thủy /False4", "Thập Diện Mai Phục /True4");
end;

function True4()
	Say("Trả lời đúng rồi! Câu hỏi thứ 2: Cái nào dưới đây không thuộc tứ đại danh cầm?", 3, "Hoàng Chung /True5", "Lục Khởi /False5", "Tiêu Vĩ /False5");
end;

function False5()
	Say("Không trả lời được à?", 3, "Hoàng Chung /True5", "Lục Khởi /False5", "Tiêu Vĩ /False5");
end;

function True5()
	Say("Không khó khăn với muội chứ? Giỏi lắm! Muội có biết khúc 'Quảng Lăng Tán' là ai viết không?", 3, "Lão Tử /False6", "Kê Kiện /True6", "Khuất Nguyên /False6");
end;

function False6()
	Say("Không biết à? Hay là muội thấy khó khăn mà lùi bước?!", 3, "Lão Tử /False6", "Kê Kiện /True6", "Khuất Nguyên /False6");
end;

function True6()
	Talk(1,"","Xem ra muội chỉ là một kẻ tầm thường. Nhưng để Sư muội <color=Red>Hà Linh Phiêu<color> thử muội xem sao! Cô ta đang ở <color=Red>Bán Sơn Phá <color>!")
	Uworld36 = SetByte(GetTask(36),1,40)
	SetTask(36,Uworld36)
	AddNote("Tại Nghênh Khách Thạch gặp Tần ỷ Phong, trả lời chính xác ba câu hỏi về Nhạc, qua ải thứ hai ")
	Msg2Player("Tại Nghênh Khách Thạch gặp Tần ỷ Phong, trả lời chính xác 3 vấn đề về Khúc nhạc, qua ải thứ hai, đến Bán sơn Pha tiếp nhận sự thử thách của Hà Linh Phiêu. ")
end;
