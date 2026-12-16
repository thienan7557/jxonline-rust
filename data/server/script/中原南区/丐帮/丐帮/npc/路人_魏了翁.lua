-- 丐帮 传功长老魏了翁 40级任务
-- by：Dan_Deng(2003-07-28)

Include("\\script\\global\\skills_table.lua")

-- T2-sects: cắt Include g_task/g_dialog (hệ dailogsys/activitysys chưa cài); Skill150Dialog dùng Talk giữ nguyên lời gốc

function main()
	UTask_gb = GetTask(8)
	if (GetSeries() == 3) and (GetFaction() == "丐帮") then
		if (UTask_gb == 40*256+30) then		--40级任务完成
			Talk(2,"L40_prise","Đệ tử từng gặp Trương đại nhân và đã đưa mật hàm cho ông ta.","Vậy thì ta yên tâm! Ngươi thật vất vả! Chuyện này ta sẽ bẩm rõ với Bang chủ, phong ngươi làm đại đệ tử cấp 40 của.")
		elseif (UTask_gb == 40*256+10) then		--40级任务中
			if (HaveItem(236) == 1) then
				Talk(4,"","Ngụy trưởng lão! Ta đã giệt trừ sát thủ Kim Quốc, đây là mật hàm lấy được trên người chúng.","Đưa ta xem.....","ả! Trong bức mật hàm này có viết tên tất cả những môn phái và tất cả những người trong triều đình cấu kết với Kim quốc. Phải giao bức mật hàm này cho Trương Tuấn đại nhân, bảo ông ấy phải hết sức đề phòng.","Ngươi phải nhanh chóng đi Dương Châu một chuyến!. Trương đại nhân hiện đang ở lữ quán'Hội hữu'. Ngươi phải giao tận tay bức mật hàm này cho ông ấy!")
				SetTask(8,40*256+20)
				AddNote("Mang mật hàm đi giao cho Trương Tuấn ")
				Msg2Player("Mang mật hàm đi giao cho Trương Tuấn ")
			else
				Talk(1,"","Thời gian cấp bách! Phải lập tức tiễu trừ ngay những chướng ngại trước mắt Trương đại nhân! ")
			end
		elseif ((UTask_gb == 40*256) and (GetLevel() >= 40)) then		--40级任务启动
			Say("Theo tin thám báo của đệ tử ở Lâm An đưa về: phái chủ hòa trong triều đình đã liên kết với bọn sát thủ người Kim. Chúng âm mưu sẽ ám sát Khu Mật sứ Trương Tuấn. Trước khi Trương đại nhân về đến Lâm An, chúng ta phải giết sạch bọn sát thủ ",2,"Xin hãy giao cho đệ tử. /L40_get_yes","Đệ tử công lực còn yếu, e không đương nổi trọng nhiệm /L40_get_no")
		elseif (UTask_gb == 40*256+20) and (HaveItem(236) == 0) then		-- 任务中物品丢失处理
			AddEventItem(236)
			Talk(1,"","Chuyện này nhất nhất đều không được sai sót. Bức mật hàm này ngươi nhớ phải luôn mang theo bên người!")
		else
			Skill150Dialog("Nếu như Đại Hạ nghiêng đổ, Cái bang ta một cây khó chống, chỉ có thể cúc cung tận tuỵ giống như Gia Cát Khổng Minh, thà chết không từ.")
		end
	else
		Skill150Dialog("Người ma ta ngưỡng mộ nhất là Gia Cát Khổng Minh, đến phút cuối vẫn trung thành!")
	end
end;

function Skill150Dialog(szTitle)
	-- T2-sects: bản gốc dựng DailogClass + G_TASK + GetLastDiagNpc/GetLocalDate/GetNpcName (chưa cài); hiển thị đúng lời gốc truyền vào
	Talk(1,"",szTitle)
end


function L40_get_yes()
	Talk(1,"","Ngươi nên cẩn thận! ")
	SetTask(8,40*256+10)
	AddNote("Nhận nhiệm vụ: Giết bọn sát thủ người Kim, bảo vệ an toàn cho Trương Tuấn ")
	Msg2Player("Nhận nhiệm vụ: Giết bọn sát thủ người Kim, bảo vệ an toàn cho Trương Tuấn ")
end;

function L40_get_no()
end;

function L40_prise()
	Talk(3,"","Đa tạ Ngụy trưởng lão! ")
	SetTask(8,50*256)
	SetRank(41)
--	AddMagic(277)
	add_gb(50)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng Bạn! Đã được thăng là: Cái Bang Long Đầu đệ tử được học Hoạt Bất Lưu Thủ ")
	AddNote("Bảo vệ an toàn cho Trương Tuấn, hoàn thành nhiệm vụ cấp 40, được thăng Long Đầu đệ tử ")
end;
