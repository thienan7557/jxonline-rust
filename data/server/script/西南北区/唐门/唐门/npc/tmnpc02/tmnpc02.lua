--description: 唐门普通弟子 竹海第二关
--author: yuanlan	
--date: 2003/3/10
-- Update: Dan_Deng(2003-08-13)
-- T2-hub: cắt Include findnpctask (hook sự kiện allbrother_0801_* chưa cài)
function main()
-- T2-hub: cắt khối hook allbrother_0801_* ở đầu main (giữ thoại gốc bên dưới)
	UTask_tm = GetTask(2)
	Uworld37 = GetByte(GetTask(37),1)
	if (Uworld37 == 20) then					--入门任务
		if (HaveItem(33) == 1) then
			Talk(1,"enroll_V2_Q1","Gậy trúc này đúng rồi! Bây giờ xin trả lời một vấn đề!")
		else
			Talk(1,"","Có được <color=Red>gậy trúc màu xanh<color> rồi đến tìm ta!")
		end
	elseif (Uworld37 >= 60) and (Uworld37 < 127) then						--已经过了这一关
		if (HaveItem(34) == 1) then
			Talk(1,"","Muốn qua ải thuận lợi, ngươi phải lấy đủ 3 cây trúc, sau đó đưa cho đồng môn ở lối ra.")
		else
			AddEventItem(34)
			Talk(1,"","Tại sao ngươi lại vứt gậy trúc trong rừng? Ta sẽ giúp ngươi nhặt lại, đừng vứt lung tung nữa! ")
		end
	else
		Talk(1,"","ở đây thời gian dài mới biết thì ra Đại Mã hầu này cũng biết tính người.")
	end
end;

function enroll_V2_Q1()
	Say("Cửu cung trận có 9 ô, mỗi ô có 1 số, sau khi điền đủ rồi, bất luận ngang hay dọc cứ 3 số cộng lại có tổng là 15, ngươi biết làm không? Hàng thứ nhất là:", 3, "4, 9, 2 /False1", "2, 4, 9 /False1", "2, 9, 4 /enroll_V2_Q2")
end;

function False1()
	Talk(1,"","Không đúng! Mấy con <color=Red>Đại Mã hầu, Đại Dã hầu<color> xem ra còn thông minh hơn ngươi!")
end;

function enroll_V2_Q2()
	Say("Đáp đúng rồi! Còn hàng thứ 2 được chưa?", 3, "7, 5, 3 /enroll_V2_Q3", "5, 3, 7 /False2", "5, 7, 3 /False2")
end;

function False2()
	Talk(1,"","Không đúng! Hãy đi hỏi <color=Red>Đại Mã hầu, Đại Dã hầu<color>đi! ")
end;

function enroll_V2_Q3()
	Say("Đúng rồi! Vậy hàng cuối cùng điền thế nào:", 3, "6, 8, 1 /False3", "8, 1, 6 /False3", "6, 1, 8 /enroll_V2_prise")
end;

function False3()
	Talk(1,"","Không đúng! Tại sao không đi hỏi <color=Red>Đại Mã hầu, Đại Dã hầu<color> chứ?")
end;

function enroll_V2_prise()
	Talk(1,"","Tốt lắm! Gậy trúc màu trắng này của ngươi! Qua ải thứ 3 tìm Tráng Đinh lấy <color=Red>gậy trúc màu tím<color> đi!")
	AddEventItem(34)
	Msg2Player("Tại ải thứ 2 trả lời Đường Môn tráng đinh về câu đố ma trận 9 số, có được gậy trúc màu trắng. ")
	Uworld37 = SetByte(GetTask(37),1,60)
	SetTask(37,Uworld37)
	AddNote("Tại ải thứ 2 trả lời Đường Môn tráng đinh về câu đố ma trận 9 số, có được gậy trúc màu trắng. ")
end;
