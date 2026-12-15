--description: 西南北区 成都府 峨嵋派10级任务亮银矿
--author: yuanlan	
--date: 2003/5/24

function main()
	SetPropState()
	AddEventItem(118)
	Msg2Player("Nhặt được một miếng Lượng Ngân Khoáng. ")
	if (GetTask(1) > 10*256) and (GetTask(1) < 20*256) then
		-- M-obj3: note UI (UI_NOTEINFO) is not implemented in this server; original call kept for reference:
		-- AddNote("Tìm thấy một miếng Lượng Ngân Khoáng trong khu rừng ở phía tây Thành Đô. ")
	end
end;
