-- 少林 路人NPC 玄觉 30级任务
-- by：Dan_Deng(2003-08-01)

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_sl = GetTask(7)
	if (GetSeries() == 0) and (GetFaction() == "少林派") then
		if (UTask_sl == 30*256+20) and (HaveItem(27) == 1) then		--30级任务完成
			Talk(2,"L30_prise","Sư thúc! Mấy người trong Tầm Tháp là tay chân của người Kim, bọn họ đã âm thầm trộm mất quyển 'Bát Nhã Ba La Mật Đa Tâm Kinh', nhưng đệ tử đã đoạt lại được, xin mời sư thúc xem qua.","A Di Đà Phật! Thật may ngươi sớm phát hiện ra âm mưu của bọn họ, đoạt về kinh thư, nếu không thì hậu quả khó lường, lần này ngươi lập công lớn rồi, bổn tọa sẽ thăng ngươi làm đệ tử 30 cấp!")
		elseif ((UTask_sl == 30*256) and (GetLevel() >= 30)) then		--30级任务
			Say("Vừa lúc nãy có vị tăng nhân lại báo cáo, nói rằng phát hiện một số người lạ mặt đang có hành vi bí ẩn trong Thiết Tháp, ngươi đồng ý đến đó xem thử không?",2,"Đồng ý!/L30_get_yes","Ta còn có việc khác. /L30_get_no")
		else							-- 常规对话
			Talk(1,"","Kim Quốc xem chúng ta như cây kim trong mắt họ, mấy lần phái người đến gây sự với Thiếu Lâm.")
		end
	else
		Talk(1,"","Võ công Thiếu Lâm chúng ta xưa đến nay đường đường chánh chánh, lòng dạ độ lượng từ bi.")
	end
end;

function L30_get_yes()
	Talk(1,"","Vất vả cho ngươi quá, phải cẩn thận đó!")
	SetTask(7,30*256+10)
	AddNote("Đi Tháp Lâm điều tra bọn người khả nghi. ")
	Msg2Player("Đi Tháp Lâm điều tra bọn người khả nghi. ")
end;

function L30_get_no()
end;

function L30_prise()
	Talk(1,"","Đa tạ sư thúc!")
	DelItem(27)
	SetTask(7,40*256)
	SetRank(4)
--	AddMagic(16)
	add_sl(40)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	AddNote("Lấy lại được Bát Nhã Ba La Mật Đa Tâm Kinh, thăng chức Hộ Pháp La Hán. ")
	Msg2Player("Chúc mừng bạn! Bạn đã thăng chức Hộ Pháp La Hán của Thiếu Lâm phái! Học được võ công La Hán Trận. ")
end;
