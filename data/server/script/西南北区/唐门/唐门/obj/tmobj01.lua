--description: 唐门20级任务 怪石阵石屋门前小石碑
--author: yuanlan	
--date: 2003/3/11
-- Update: Dan_Deng(2003-08-13)

function main()
	UTask_tm = GetTask(2);
	if (UTask_tm == 20*256+20) then		-- 20级任务，第一步：打四个字
		if (HaveItem(37) == 1) and (HaveItem(38) == 1) and (HaveItem(39) == 1) and (HaveItem(40) == 1) then
			Talk(9, "", "Cho dù ngươi đã tìm được 4 chữ 'Thiện Nhập Giả Tử', tại sao còn dám ở lại? Chẳng lẽ trên đời này có người không sợ chết?", "Thiên hạ không có ai không sợ chết, nhưng không thể gặp được người thân chẳng phải đau khổ hơn chết sao?", "Rốt cục ngươi là ai?", "Vãn bối là Đệ tử Đường Môn, đến mời Sư cô trở về Đường Môn đoàn tụ với Chưởng môn sư huynh! ", "Ta không có huynh trưởng gì hết! Người thân của ta đã chết hết rồi! Năm xưa lúc ta bị đuổi khỏi Sư môn, không có ai nói giúp ta một lời nào! Lúc đó ta đã thề, đời này sẽ không bước vào Đường Môn nữa bước! ", "Nếu Sư cô không có chút lưu luyến với Đường Môn, tại sao lại ẩn cư ở Trúc Hải hậu sơn?", "Đường U:.....", "Sư cô, đã nhiều năm nay, Chưởng môn cứ hối tiếc đã không cản Sư phụ đuổi Sư cô ra khỏi gia môn, tại sao người không cho ông ta một cơ hội bù đắp? Huống chi huynh muội tình thâm hà tất chỉ vì một lúc nóng giận mà ân hận cả đời?", "Ngươi không cần nhiều lời! Được! Ta cho ngươi một cơ hội. Năm đó lúc ta rời khỏi gia môn. Nhất thời vứt Kim Hạng khuyên của cha tặng xuống Phỉ Thúy hồ. Nếu ngươi có thể tìm giúp ta, ta sẽ tha thứ cho bọn họ! ")
   		DelItem(37)	
			DelItem(38)
			DelItem(39)
			DelItem(40)
			SetTask(2, 20*256+40)
			-- M-obj3: note UI (UI_NOTEINFO) is not implemented in this server; original call kept for reference:
			-- AddNote("Trên bia đá trước phòng Đường U, nhận nhiệm vụ đi hồ Phỉ Thúy tìm Kim Hạng Quyển ")
		else
			Talk(1,"","Bạn không có khẩu quyết, không thể thông qua bia đá nói chuyện với Đường U.")
			-- M-obj3: note UI (UI_NOTEINFO) is not implemented in this server; original call kept for reference:
			-- AddNote("ở phía trước bia đá tại Vô Tâm Cốc biết là phải tìm khẩu quyết bia đá trong cốc trước. ")
		end
	elseif (UTask_tm == 20*256+40) then
		if (HaveItem(41) == 1) then
			Talk(2, "", "Sư cô! Đệ tử đã đã tìm được Kim Hạng khuyên dưới Phỉ Thúy hồ, Sư cô có thể suy nghĩ lại không?", "Ngươi đưa Kim Hạng khuyên cho Đại ca ta, thấy chiếc vòng này sẽ biết ta đã tha thứ cho huynh ấy.")
	  		SetTask(2, 20*256+60)
	  		Msg2Player("Đường U lệnh cho bạn mang Kim Hạng Quyển giao cho Đường Cừu chưởng môn. ")
-- M-obj3: note UI (UI_NOTEINFO) is not implemented in this server; original call kept for reference:
--   			AddNote("Đường U lệnh cho bạn mang Kim Hạng Quyển giao cho Đường Cừu chưởng môn. ")
		else								--没有得到或者丢失，金项圈可以反复打
			Talk(1,"","Nếu ngươi có thể tìm được cho ta chiếc Kim Hạng khuyên dưới Phỉ Thúy hồ, ta sẽ tha thứ cho bọn họ! ")
		end
	elseif ((UTask_tm == 20*256+60) and (HaveItem(41) == 0)) then		-- 道具丢了
		AddEventItem(41)
		Talk(1,"","Sao ngươi nhiều chuyện thế! Để chiếc vòng lại đây! Còn ngươi thì biến mau đi!")
	elseif (UTask_tm >= 30*256) then
		Say("Ta sống thanh tịnh một mình quen rồi, không thích ai quấy nhiễu! Chuyện cũ qua rồi, nói nhiều vô ích, ngươi về đi!", 0)
	else
		Talk(1,"","Trên bia đá có viết: 'Thiện Nhập Giả, sát vô xá'. Chữ 'sát' viết bằng màu máu rất là đặc biệt. ")
	end
end;
