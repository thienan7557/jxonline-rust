--description: 唐门普通弟子 竹海第三关
--author: yuanlan	
--date: 2003/3/10
-- Update: Dan_Deng(2003-08-13)
-- T2-hub: cắt Include findnpctask (hook sự kiện allbrother_0801_* chưa cài)
function main()
-- T2-hub: cắt khối hook allbrother_0801_* ở đầu main (giữ thoại gốc bên dưới)
	UTask_tm = GetTask(2)
	Uworld37 = GetByte(GetTask(37),1)
	if (Uworld37 == 60) then					--入门任务
		if (HaveItem(33) == 0) then
			Talk(1,"","Lấy được gậy trúc màu xanh rồi đến tìm ta!")
		elseif (HaveItem(34) == 0) then
			Talk(1,"","Lấy được gậy trúc màu trắng rồi đến tìm ta!")
		else
			Talk(1,"enroll_V3_Q1","Đáp đúng 3 quẻ của ta, thì có thể lấy được <color=Red>gậy trúc màu tím<color>. Nghe kỹ đây:")
		end
	elseif (Uworld37 == 80) then						--已经过了三关
		if (HaveItem(35) == 1) then
			Talk(1,"","Muốn qua ải thuận lợi, ngươi phải lấy đủ 3 cây trúc, sau đó đưa cho đồng môn ở lối ra.")
		else
			AddEventItem(35)
			Talk(1,"","Tại sao ngươi lại vứt gậy trúc trong rừng? Ta sẽ giúp ngươi nhặt lại, đừng vứt lung tung nữa! ")
		end
	elseif (GetFaction() == "唐门") then
		Talk(1,"","Mọi người đều là huynh đệ đồng môn, ngươi không cần xông vào Trúc Hải Tam Quan! ")
	else
		Talk(1,"","Đừng chạy lung tung, coi chừng bị khỉ cắn!")
	end
end;

function enroll_V3_Q1()
	Say("Quẻ thứ nhất là 'Chính Nam và Chính Đông':", 3, "Liệt Hỏa Oanh Lôi /enroll_V3_Q2", "Nghịch như nước lửa /False1", "Đổ dầu vào lửa /False1")
end;

function False1()
	Talk(1,"","Quẻ thứ nhất đáp sai rồi, có thể mấy con khỉ đó sẽ nói cho ngươi biết.")
end;

function enroll_V3_Q2()
	Say("Đúng rồi! Quẻ thứ 2 là 'Đông Nam và Chính Bắc':", 3, "Núi cao sông dài /False2", "Mưa gió khởi sinh /enroll_V3_Q3", "Thế như vũ bão /False2")
end;

function False2()
	Talk(1,"","Không đúng! Sao không hỏi mấy con khỉ?")
end;

function enroll_V3_Q3()
	Say("Đúng rồi! Quẻ cuối là 'Tây Bắc và Tây Nam':", 3, "Phong Hành Thủy Thượng /False3", "Thiên tai địch họa /enroll_V3_prise", "Non sông gấm vóc /False3")
end;	

function False3()
	Talk(1,"","Sai rồi! Đừng tưởng ngươi thông minh hơn con khỉ, không chừng nó biết nhiều hơn đấy! ")
end;

function enroll_V3_prise()
	Talk(1,"","3 quẻ ngươi đều đáp đúng, đây là gậy trúc màu tím của ngươi. Nếu lấy đủ 3 cây gậy trúc giao cho đồng môn ở lối ra, sẽ thuận lợi qua ải.")
	AddEventItem(35)
	Msg2Player("Tại ải thứ 3 trả lời Đường Môn tráng đinh câu đố về 8 quẻ bói, có được gậy trúc tím. ")
	Uworld37 = SetByte(GetTask(37),1,80)
	SetTask(37,Uworld37)
	AddNote("Tại ải thứ 3 trả lời Đường Môn tráng đinh câu đố về 8 quẻ bói, có được gậy trúc tím. ")
end;	
