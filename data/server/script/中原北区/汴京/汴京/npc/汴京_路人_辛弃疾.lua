-- 汴京 路人NPC 辛弃疾（少林入门任务）
-- by：Dan_Deng(2003-08-01)

function main()
	Uworld38 = GetByte(GetTask(38),2)
	if ((Uworld38 == 10) and (HaveItem(122) == 0)) then		--入门任务进行中
		Say("Đời người không ai không có hiểm nguy! Qua rồi sẽ rèn luyên thêm bản tính kiên cường",2,"Ta Cho rằng: Đó là: Cái gì mình khôn muốn thì đừng làm cho người khác /enroll_S2_A","Trên đường thấy chuyện bất bình không thể làm ngơ. Đó mới là hiệp nghĩa /enroll_S2_B")
	else
		Talk(1,"","Hãy cố gắng nỗ lực nhé! Vì nước vì dân! Vì bá tánh thiên hạ.")
	end
end;

function enroll_S2_A()
	Say("Đời người không ai không có hiểm nguy! Qua rồi sẽ rèn luyên thêm bản tính kiên cường",3,"Hãy cố gắng nổ lực nhé. Vì nước vì dân. Vì thiên hạ bá tánh /enroll_S2_wrongA","Để ta suy nghĩ, tìm một cách giải quyết tốt nhất /enroll_S2_correct","Cho dù được lợi cho mình thì cũng đừng làm cho người khác bị tổn thương /enroll_S2_wrongA")
end;

function enroll_S2_B()
	Say("ở đây có 500 lượng bạc, xin nhận lấy!",3,"Đa tạ /enroll_S2_wrongB","Ta có thể giúp cho ngươi được gì đây? /enroll_S2_wrongB","Thật sự không dám làm phiền /enroll_S2_correct")
end;

function enroll_S2_correct()
	Talk(1,"","Xem như ta và ngươi có duyên! Tặng ngươi Quảng Hoắc Hương này để làm quà tao ngộ!")
	AddEventItem(122)
	Msg2Player("Nhận được Quảng Hoắc Hương ")
	AddNote("Trả lời được câu hỏi của Tân Khí Tật, nhận được Quảng Hoắc Hương ")
end;

function enroll_S2_wrongA()
	Talk(1,"","Đời người không ai không có hiểm nguy! Qua rồi sẽ rèn luyên thêm bản tính kiên cường")
end;

function enroll_S2_wrongB()
	Talk(1,"","Người thấy tiền là sáng mắt thì làm sao có thể phát huy chính khí? Ngươi thật khiến ta thất vọng!")
end;
