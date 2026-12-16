-- 丐帮 路人NPC 丐帮弟子1 20级任务
-- by：Dan_Deng(2003-07-28)

function main()
	UTask_gb = GetTask(8)
	if (UTask_gb == 20*256) and (GetLevel() >= 20) and (GetFaction() == "丐帮") then		--20级任务
		Say("Cái tên Mạnh Viễn Tài đó vốn cho mình là con cháu của Trưởng lão Cái Bang. Ngày thường hay ngông nghênh khoác lác với huynh đệ trong bang. Hắn biết rõ mình sai, nhưng vẫn cố chấp. Kết quả là bị đánh cho một trận, thật là đáng đời! ",2,"Dạy dỗ nghịch tử /L20_get_yes","Chính nhân hành đạo /L20_get_no")
	elseif (UTask == 20*256+10) then
		Talk(1,"","Ngươi nhất định phải cẩn thận! Cái tên Mạnh Viễn Tài ỷ thúc thúc hắn là Trưởng lão Cái Bang mới dám bắt nạt người như thế!")
	else
		Talk(1,"","Mạnh Viễn Tài thường bắt nạt đệ tử cấp thấp, thật là tồi tệ! ")
	end
end;

function L20_get_yes()
	Talk(3,"after_get","Lý nào như vậy! Mạnh Viễn Tài hiện đang ở đâu?","Hình như ở phía Tây rừng, ngươi nhớ đừng gây chuyện với hắn, nếu đắc tội với Mạnh trưởng lão thì phiền phức lắm! "," Ngươi yên tâm! Ta nhất định sẽ 'giúp hắn' thấy lại chính đạo! ")
end;

function after_get()
	SetTask(8,20*256+10)
	AddNote("Nhận nhiệm vụ cấp 20: Giáo huấn Mạnh Viễn Tài ")
	Msg2Player("Nhận nhiệm vụ cấp 20: Giáo huấn Mạnh Viễn Tài ")
end

function L20_get_no()
	Talk(2,"","Huynh đệ! Nhẫn nhục chút đi! Như vậy chẳng tốt hơn sao?","ầy! ")
end;
