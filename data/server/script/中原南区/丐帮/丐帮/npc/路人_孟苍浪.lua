-- 丐帮 执法长老孟苍浪 20级任务
-- by：Dan_Deng(2003-07-28)

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_gb = GetTask(8);
	if (GetSeries() == 3) and (GetFaction() == "丐帮") then
		if (UTask_gb == 20*256+20) then			--带着20级任务
			Talk(2,"L20_prise","Ta vừa dạy cho Mạnh Viễn Tài một bài học, cảnh cáo hắn sau này không được ức hiếp huynh đệ trong bang, nếu như ta có làm sai, xin Mạnh trưởng lão trách phạt!","Ngươi làm rất đúng! Chỉ tại ta thường ngày quá nuông chiều đứa cháu này, lần này ngươi cho nó một bài học. Rất tốt! Ta công tư phân minh. Lần này phogn ngươi là đệ tử cấp 20!")
		else
			Talk(1,"","Mạnh Viễn tài ngày càng kêu ngạo, chỉ tại vì ta đã quá cưng chiều nó!")
		end
	else
		Talk(1,"","Cái Bang chúng ta đối địch với Kim Quốc, Kim Quốc xem chúng ta như cái gai trong mắt, toàn lực giết đệ tử Cái Bang.")
	end
end;

function L20_prise()
	SetTask(8,30*256)
	SetRank(39)
--	AddMagic(129)
	add_gb(30)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng Bạn!. Đã được thăng là: Cái Bang Chấp Bát đệ tử. Học đượcHóa hiểm Vi Di ")
	AddNote("Chúc mừng Bạn!. Đã được thăng là: Cái Bang  Chấp Bát đệ tử. Học được Hóa Hiểm Vi Di ")
end
