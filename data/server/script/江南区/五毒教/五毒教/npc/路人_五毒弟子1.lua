-- 五毒 路人NPC 五毒弟子1 入门任务
-- by：Dan_Deng(2003-08-05)

function main()
	Uworld37 = GetByte(GetTask(37),2)
	if (Uworld37 == 10) then		-- 入门任务中
		if ((HaveItem(227) == 1) and (HaveItem(223) == 1) and (HaveItem(225) == 1) and (HaveItem(226) == 1) and (HaveItem(227) == 1)) then
			Talk(1,"","Oa! Tại sao lại Khổng tước vũ tặng cho ta vậy. Phải mang đến tặng cho sư huynh ở trong động này mới đúng. ")
		else
			Talk(1,"","Thời gian luyện công vẫn chưa đủ, tại sao ngươi lại ra đây? Xem cái bộ dạng đờ đẫn của ngươi kìa. Làm sao có thể trở thành đệ tử của bổn môn? Suốt đời chỉ có mơ mà thôi. ")
		end
	elseif (Uworld37 == 0) and (GetLevel() >= 10) and (GetFaction ~= "五毒教") then		--入门任务
		Say("Muốn trở thành đệ tử ký danh của bổn môn, cần phải thử luyện qua Ngũ Độc động này. Ngươi có muốn thử không",2,"Dạ! Để ta thử xem! /enroll_get_yes","Không, ta chỉ đến tham quan. /no")
	else							-- 常规对话
		Talk(1,"","Đừng có chạy loạn như vậy. Độc trùng nuôi trong động mà cắn thì ngươi vô phương cứu chữa. ")
	end
end;

function enroll_get_yes()
	Uworld37 = SetByte(GetTask(37),2,10)
	SetTask(37,Uworld37)
	AddNote("Nhận nhiệm vụ đến Ngũ Độc động luyện công, đi vào trong động, bạn sẽ nhận được 5 sợi lông mao chim Khổmg Tước. ")
	Msg2Player("Nhận nhiệm vụ đến Ngũ Độc động luyện công, đi vào trong động, bạn sẽ nhận được 5 sợi lông mao chim Khổmg Tước. ")
end;

function no()
end;
