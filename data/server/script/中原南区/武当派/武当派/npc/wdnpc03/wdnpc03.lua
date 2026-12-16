--description: 武当派叶继美　武当10级任务
--author: yuanlan	
--date: 2003/5/14
-- Update: Dan_Deng(2003-08-17)
-- T2-rest: cắt Include findnpctask (hook sự kiện xuân 2008) và g_task/g_dialog (hệ dailogsys/activitysys chưa cài)

function main()
	UTask_wd = GetTask(5)
	local szTitleMsg
	local bOpts = false
	if (UTask_wd == 10*256+20) then 
		SetTask(5, 10*256+50)
		AddNote("Tại chỗ của Diệp Tiếp Mĩ học được Đạo Đức Kinh ")
		Msg2Player("Tại chỗ của Diệp Tiếp Mĩ học được Đạo Đức Kinh ")
		szTitleMsg = "<npc>«Đạo Đức Kinh»Theo như tổ sư Đạo Giáo Lão Tử, quyển đầu tiên của Đạo Kinh có 37 chương, quyển sau Đức Kinh có 44 chương"
		bOpts = true
	elseif (UTask_wd == 10*256+50) then 
		szTitleMsg = "<npc>Nội dung của <Đạo Đức Kinh> bát đại tinh thâm, không phải là có thể lĩnh ngộ trong một khoảng thời gian ngắn, ngươi hãy học thuộc 5 chương trước đi."
		bOpts = true
	elseif (UTask_wd < 10*256+20) and (GetFaction() == "武当派") then								--尚未接10级任务
		szTitleMsg = "<npc>Không biết«Đạo Đức Kinh», sao trở thành đệ tử của Võ Đang?"
	elseif (UTask_wd >= 20*256) and (GetFaction() == "武当派") then					--已经完成10级任务，尚未出师
		szTitleMsg = "<npc>Hôm nay ngươi đã học«Đạo Đức Kinh»chưa?"
	elseif (UTask_wd >= 70*256) then							--已经出师
		szTitleMsg = "<npc>Khi ta còn trẻ như ngươi, cũng là một đại trượng phu khoẻ mạnh, đến nay mới biết trời cao đất rộng, ngươi tuy là đệ tử xuất sư của bổn phái, nhưng cũngkhông được xem thường người khác."
	else
		szTitleMsg = "<npc>«Đạo Đức Kinh»Theo như tổ sư Đạo Giáo Lão Tử, quyển đầu tiên của Đạo Kinh có 37 chương, quyển sau Đức Kinh có 44 chương. Tất cả có hơn 5000 chữ, noưng nội dung thì bác đại tinh thâm."
	end
	-- T2-rest: bản gốc dựng DailogClass + G_TASK + GetLastDiagNpc/GetLocalDate/GetNpcName (chưa cài); giữ nguyên lời gốc bằng Say/Talk
	if bOpts then
		Say(szTitleMsg, 5, "Chương 1 /ch1", "Chương 25 /ch2", "Chương 33 /ch3", "Chương 41 /ch4", "Chương 42 /ch5")
	else
		Talk(1,"",szTitleMsg)
	end
end;

function ch1()
	Talk(1,"","Đạo khả đạo, phi thường đạo, danh khả danh, phi thường danh.")
end;

function ch2()
	Talk(1,"","Nhân pháp điạ, địa pháp thiên, thiên pháp đạo, đạo pháp tự nhiên.")
end;

function ch3()
	Talk(1,"","Trí nhân giả trí, tự trí giả minh, thắng nhân giả hữu lực, tự thắng giả cường.")
end;

function ch4()
	Talk(1,"","Đại phương vô ngung, đại khí vãn thành, đại âm hy thanh, đại tượng vô hình.")
end;

function ch5()
	Talk(1,"","Đạo sinh nhất, nhất sinh nhị, nhị sinh tam, tam sinh vạn vật.")
end;
