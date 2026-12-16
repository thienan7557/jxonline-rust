--description: 峨嵋派谢云萝
--author: yuanlan	
--date: 2003/3/3
-- Update: Dan_Deng(2003-08-12)

function main()
	UTask_em = GetTask(1);
	Uworld36 = GetByte(GetTask(36),1)
	if (Uworld36 == 60) then		--入门任务
		Msg2Player("Tiếp nhận thử thách võ công của Từ Toàn Thiên pha đón khách được Bạch Ngọc như ý ")
		Say("Thử thách của 3 sư tỷ không khó khăn với muội! Cửa 'văn' xem như muội đã qua, nhưng cũng cần phải qua ải 'võ'. Trong thử thách đầu tiên cần phải qua Toàn Thiên Phá Nghênh Khách Trận, lấy được <color=Red>Bạch Ngọc Như ý<color>, muội muốn xông trận không?", 2, "Xông trận /yes", "Không xông /no")
	elseif (Uworld36 == 70) then
		if (HaveItem(17) == 0) then
			Talk(1,"","Sau khi lấy được <color=Red>Bạch Ngọc Như ý<color>, rời khỏi Toàn Thiên Phá ở cửa ra và trao cho Diệu Trần sư tỷ.")
		else
			Talk(1,"","Trao <color=Red>Bạch Ngọc Như ý<color> cho Diệu Trần ở <color=Red>lối ra Toàn Thiên Phá<color>.")
		end
--	elseif ((UTask_em > 5*256) and (UTask_em < 5*256+60)) then 					--尚未完成前三关
--		Talk(1,"","谢云萝：要想加入本派，必须先通过茶琴书的考验，你都做到了吗？")
--	elseif (GetFaction() == "峨嵋派") then   				--已经入门，尚未出师
--		Talk(1,"","谢云萝：你已经是本派弟子，不必再闯钻天坡了。")
	elseif (UTask_em == 70*256) then   						--已出师
		Talk(1,"","Rảnh rỗi hãy vể thăm tỷ muội ta!")
	else
		Talk(1,"","….Đình tiền tạc dạ nhất chi mai")
	end
end;

function yes()
--	SetPos(1766, 5136);				--把玩家传送入迷宫
	Uworld36 = SetByte(GetTask(36),1,70)
	SetTask(36,Uworld36)
	AddNote("Khi vào Toàn Thiên Pha phải chịu sự thử thách của Tạ Vân La, xông vào Toàn Thiên Pha và đoạt Bạch Ngọc Như ý từ trong Nghênh khách trận ")
	Msg2Player("Khi vào Toàn Thiên Pha phải chịu sự thử thách của Tạ Vân La, xông vào Toàn Thiên Pha và đoạt Bạch Ngọc Như ý từ trong Nghênh khách trận ")
end;

function no()
end;
