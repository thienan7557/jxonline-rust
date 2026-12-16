---中原南区\武当派\武当派\npc\wdnpc06.lua
--description: 武当派周云泉　武当40级任务
--author: yuanlan	
--date: 2003/5/15
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-17)
-- updage by xiaoyang(2004\4\15) 武当90级任务
-- T2-rest: cắt Include g_task/g_dialog/dailogsay (hệ dailogsys/activitysys chưa cài)

function main()
	

	local szTitleMsg = "<npc>Gần đây ta có rất nhiều việc giải quyết, ngươi đến đây có việc gì."
	-- T2-rest: bản gốc CreateNewSayEx + dailogsys (chưa cài); giữ nguyên lời gốc + 2 lựa chọn bằng Say
	Say(szTitleMsg, 2, "Nhiệm vụ kỹ năng cấp 150/dailog150skill", "Muốn thỉnh giáo việc khác/org_dailog")
end

function org_dailog()
	UTask_wd = GetTask(5)
	Uworld129 = GetTask(129)
	if((UTask_wd == 40*256) and (GetLevel() >= 40) and (GetFaction() == "武当派")) then
		Say("Ngươi có thể giúp ta không? Chưởng môn muốn ta đem <color=Red>1 lá thư<color> đến <color=Red>Kê Quán động<color> đưa cho <color=Red>Nhuận Nương<color>, đột nhiên ta đang có chuyện gấp, ngươi thay ta đưa thư được không?", 2, "Không thành vấn đề!/L40_get_yes", "Xin lỗi, ta còn có việc khác /L40_get_no")
	elseif (UTask_wd >= 40*256+20) and (UTask_wd <= 40*256+40) and (HaveItem(163) == 0) then		-- 道具丢了
		AddEventItem(163)
		Talk(1,"","Ngươi thật lỗ mãng! Thư của chưởng môn đã không cầm còn muốn chạy nữa?")
	elseif (UTask_wd == 40*256+60) and (HaveItem(164) == 1) then					--有润娘的回信
		Talk(2, "", "Chu sư huynh! Ta đã giúp huynh đưa thư rồi, đây là thư hồi âm của Nhuận Nương!", "Vất vả cho ngươi quá! Đi giao lá thư hồi âm này cho Chưởng môn đi! Chưởng môn ở trong Tử Tiêu điện.")
		Msg2Player("Về tới núi Võ Đang tìm Chu Vân Tuyền, biết được nên giao thư cho chưởng môn. ")
		AddNote("Về tới núi Võ Đang tìm Chu Vân Tuyền, biết được nên giao thư cho chưởng môn ")
		SetTask(5,40*256+80)
	elseif (UTask_wd == 40*256+80) and (HaveItem(164) == 0) then			-- 道具丢了
		AddEventItem(164)
		Talk(1,"","Ngươi để quên thư ở chỗ ta rồi!")
	elseif (Uworld129 == 10) then
		Talk(12,"Uworld129_admit","Đạo huynh là một trong 6 vị hào kiệt Võ Đang! Tại hạ đã nghe danh từ lâu, hôm nay mới được lên núi thỉnh giáo.","Tốt!.Chu mỗ đã lâu chưa có đối thủ thực thụ, chân tay ngứa ngáy lắm rồi!"," Võ Đang đạo gia tiên hương, tiểu tử không dám qua mặt. Làm sao ta dám tỷ đấu như vậy?","Ta vốn không thích chèn ép kẻ khác, Các hạ lần đầu lên Võ Đang, cách tỷ thí do ngươi quyết định."," Võ học nhất đạo lưu truyền đến ngày nay, tự cổ có các phần nội ngoại gia. Xin hỏi nên xem trọng loại nào?","Nội gia luyện khí, ngoại gia luyện thân. Không có thân thể tốt thì làm sao định thần? Do đó nên xem trọng ngoại gia."," Không phải! Thiên địa vạn vật, tạo hóa sử nhiên. Nếu lấy tâm ngự khí, lấy khí quan tức, tức thông tự nhiên mới tu luyện được chính đạo.","Tâm gì? Khí gì? Nếu một người có 3, 5 bệnh, hàng ngày nôn mửa ra máu, thì cái gì gọi là thiên địa."," Võ công mạnh nhất biểu hiện ở bên ngoài. Nhưng.....","Được rồi! Ta cãi không lại ngươi. Nếu muốn chứng minh những thứ này, hay là ngươi đi tìm Sư đệ Lý Thiên Mục của ta!"," Xin Chu đại hiệp thứ lỗi","Đi mau! Ngươi làm ta chịu hết nổi rồi!")
   elseif(Uworld129 == 30)then
   	Talk(6,"Uworld129_admit2","Bằng hữu! Mau qua đây!","Chu huynh có gì chỉ giáo?","à! Cho ngươi xem thứ này!",".....Thư nhà? Chúc mừng Chu huynh!","Ha ha! Cha mẹ ở nhà đợi ta, ta phải lập tức xuống núi! Nhờ Bằng hữu chuyển lời cho Sư huynh đệ ta giùm."," ở đời lấy chữ hiếu làm đầu! Chu huynh yên tâm!")
   elseif (Uworld129 > 10) and (Uworld129 < 60)then
   	Talk(1,"","Võ Đang giữ vị trí quan trọng của võ lâm Trung Nguyên, đến Võ Đang bàn luận về võ công là ngươi tìm đúng chỗ rồi.")
	elseif (UTask_wd == 40*256+20) then
		Talk(1,"","<color=Red>Nhuận Nương<color> ở trong <color=Red>Kê Quán động<color>.")
	elseif (UTask_wd > 40*256+20) and (UTask_wd < 40*256+80) then					--已经接到40级任务，尚未完成
		Talk(1,"","Gặp Nhuận Nương chưa? Mọi việc thế nào?")
	elseif (UTask_wd >= 50*256) and (GetFaction() == "武当派") then					--已经完成40级任务，尚未出师
		Talk(1,"","Ân oán giữa Sư phụ và Nhuận Nương, ta có nghe qua, chỉ vì Sư phụ hình như không muốn nhắc đến, chúng ta làm đệ tử cũng không nên hỏi nhiều quá.")
	elseif (UTask_wd >= 70*256) then							--已经出师
		Talk(1,"","Chúng ta được làm đồng môn, tức là có duyên, người hữu duyên sau này sẽ gặp lại, xin hãy bảo trọng! ")
	else
		dailog150skill()
	end
end

function dailog150skill()
	-- T2-rest: bản gốc dựng DailogClass + G_TASK + GetLastDiagNpc/GetLocalDate/GetNpcName (chưa cài); hiển thị đúng lời gốc truyền vào
	Talk(1,"","<npc>Ta luôn tự khuyên mình tại Võ Đang Sơn chăm chỉ luyện võ công, đem tất cả tinh lực đưa vào tu luyện võ học, từ trước đến giờ không có nghĩ đến việc lấy vợ sinh con, cho đến bây giờ thì đã qua cái thời xuân ấy rồi, trong lòng cũng có chút u sầu.")
end

function L40_get_yes()
	Talk(1,"","Đa tạ! <color=Red>Nhuận Nương<color> ở trong <color=Red>Kê Quán động<color>, hãy mang bức thư này đi!")
	Msg2Player("Được chưởng môn giao lá thư để đưa cho Nhuận Nương. ")
	AddEventItem(163)
	SetTask(5, 40*256+20)
	AddNote("Tại bờ hồ Thanh Thuỷ gặp Chu Vân Tuyền, nhận nhiệm vụ Nhuận Nương, đến động Kê Quán Phục Ngưu sơn đưa thư cho một người gọi là Nhuận Nương. ")
	Msg2Player("Tại bờ hồ Thanh Thuỷ gặp Chu Vân Tuyền, nhận nhiệm vụ Nhuận Nương, đến động Kê Quán Phục Ngưu sơn đưa thư cho một người gọi là Nhuận Nương. ")
end;

function L40_get_no()
	Say("Vậy ta tìm người khác giúp. ")
end;

function Uworld129_admit()
	SetTask(129,20)  --设置任务变量20
	Msg2Player("Sau khi nói chuyện với Chu Vân Tuyền, quay lại tìm Lý Thiên Mục. ")
	AddNote("Sau khi nói chuyện với Chu Vân Tuyền, quay lại tìm Lý Thiên Mục. ")
end

function Uworld129_admit2()
	SetTask(129,40)
	Msg2Player("Sau khi nói chuyện với Chu Vân Tuyền, quay lại tìm Lý Thiên Mục. ")
	AddNote("Chu Vân Tuyền nhận thư gia đình, ngươi vui mừng cho hắn, đáp ứng thay hắn nói với Lý Thiên Mục. ")
end
