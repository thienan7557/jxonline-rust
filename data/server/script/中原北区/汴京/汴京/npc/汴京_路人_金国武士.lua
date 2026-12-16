-- 汴京 路人NPC 武士（少林入门任务）
-- by：Dan_Deng(2003-08-01)

function main()
	Uworld38 = GetByte(GetTask(38),2)
	if ((Uworld38 == 10) and (HaveItem(218) == 0)) then		--入门任务进行中
		Say("Thiếu Lâm? Thân đang ở trong lãnh địa của đại Kim quốc này mà vẫn còn tâm trí nghĩ đến bọn Thiếu Lâm xảo quyệt kia ư? ",2,"Kiên trì /enroll_S3_step2","Tiếp tục suy nghĩ /enroll_S3_wrong")
	else
		Talk(1,"","Chỉ có người nào có được phẩm chất kiên trì bất biến thì mới có thể thực hiện lý tưởng của mình.")
	end
end;

function enroll_S3_step2()
	Talk(1,"enroll_S3_step3","Hảo tiểu tử, còn dám ương ngạnh ư?")
	Msg2Player("Đánh cho ngươi môt trận thật đau đớn ")
end;

function enroll_S3_step3()
	Say("Ta cho ngươi thêm một cơ hội. Nói! Ngươi có ghét cái bọn Thiếu Lâm đó không?",2,"Vẫn cứ kiên trì /enroll_S3_correct","Tiếp tục suy nghĩ /enroll_S3_wrong")
end;

function enroll_S3_correct()
	Talk(1,"","Khá lắm! Chỉ có người nào có được phẩm chất kiên trì bất biến thì mới có tư cách làm nên đại sự. Tặng ngưoi món này. ")
	AddEventItem(218)
	Msg2Player("Nhân được Kiên Tinh Thạch ")
	AddNote("Chứng minh được sự kiên quyết của mình, nhận được Kiên Tinh Thạch ")
end;

function enroll_S3_wrong()
	Talk(1,"","Cái tên ngu ngốc này! Đừng có làm ô nhục bốn chữ 'Kiên nhẫn bất bạt' đó nhé!")
end;
