-- 地图物品 少林寺后松林 石头1 少林50级任务
-- by：Dan_Deng(2003-08-04)

function main()
	UTask_sl = GetTask(7)
	if (UTask_sl == 50*256+30) and (HaveItem(28) == 0) then		--少林50级任务中
		i = GetTaskTemp(47)
		if (i == 2) then
			Talk(1,"","Tảng đá dần được xê dịch, bạn hình thấy phía dưới hình như có 1 quyển sách")
			AddEventItem(28)
			-- M-obj3: note UI (UI_NOTEINFO) is not implemented in this server; original call kept for reference:
			-- AddNote("Lấy được Dịch Cân Kinh. ")
			Msg2Player("Lấy được Dịch Cân Kinh. ")
			SetTaskTemp(47,0)			--复位临时变量，万一再来打...
		elseif (i == 1) then
			Talk(1,"","Bạn thử dùng sức đẩy tảng đá, hìh như nó có chút lay chuyển")
			SetTaskTemp(47,2)
		else
			Talk(1,"","Bạn thử dùng sức đẩy tảng đá, nhưng nó cứ nằm trơ trơ ")
			SetTaskTemp(47,1)
		end
	else
		Talk(1,"","Bạn thử dùng sức đẩy tảng đá, nhưng nó cứ nằm trơ trơ ")
	end
end;
