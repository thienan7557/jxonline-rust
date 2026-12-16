--description: 峨嵋派何怜飘
--author: yuanlan	
--date: 2003/3/3
-- Update: Dan_Deng(2003-08-12)

function main()
	UTask_em = GetTask(1);
	Uworld36 = GetByte(GetTask(36),1)
	if (Uworld36 == 40) then		--入门任务
		Msg2Player("Thử thách thứ ba của Hà Linh Phiêu là đối 3 câu đối. ")
		Say("Muội đã vượt qua 2 thử thách, cũng có chút bản lĩnh! Nhưng nếu đối được 3 vế đối của ta, ta mới phục muội. Vế đối thứ nhất là: Nhất đạn lưu thủy tái đạn nguyệt.", 3, "Bán nhập giang phong bán nhập vân /True7", "Nhất thốn tương tư nhất thốn khôi /False7", "Bán hào xuân thủy nhất thành hoa /False7")
	elseif (Uworld == 60) then 					--完成前三关
		Talk(1,"","Chúc mừng muội đã qua 3 cửa thử thách, hãy đi tìm Sư muội <color=Red>Tạ Vân Lâu<color>! Cô ta đang ở <color=Red>lối vào Toàn Thiên Phá<color>.")
--	elseif ((UTask_em > 5*256) and (UTask_em < 10*256)) then 					--尚未入门
--		Talk(1,"","何怜飘：要想加入本派，必须先通过茶琴书的考验，然后再闯钻天坡得到白玉如意，你都做到了吗？")
--	elseif (GetFaction() == "峨嵋派") then   				--已经入门，尚未出师
--		Talk(1,"","何怜飘：现在咱们是同门好姐妹了，我真开心！")
	elseif (UTask_em == 70*256) then							--已经出师
		Talk(1,"","Trên đường phiêu bạt giang hồ, nhớ đừng quên những tỷ muội nơi này! ")
	else
		Talk(1,"","Giang hồ đầy hiểm ác, võ lâm đầy chuyện thị phi!")
	end
end;

function False7()
Say("Đối không ra à?", 3, "Bán nhập giang phong bán nhập vân /True7", "Nhất thốn tương tư nhất thốn khôi /False7", "Bán hào xuân thủy nhất thành hoa /False7");
end;

function True7()
Say("Đối rất chỉnh. Vế đối thứ 2: Tắc thân thiên địa cánh hoài cổ ", 3, "Vạn lí bi thu thường tác khách /False8", "Đơn độc Thương mãng tự vịnh thơ /True8", "Không mệnh tuế nguyệt dịch tha đà /False8");
end;

function False8()
Say("Chịu thua sao?", 3, "Vạn lí bi thu thường tác khách /False8", "Đơn độc Thương mãng tự vịnh thơ /True8", "Không mệnh tuế nguyệt dịch tha đà /False8");
end;

function True8()
Say("Hay lắm! Vế đối thứ 3 là: Nhất minh phân nhật nguyệt", 3, "Tư canh tâm thượng điền /False9", "Nhàn khan môn trung mộc /False9", "Ngũ nhạc các khâu sơn /True9");
end;

function False9()
Say("Hãy nghĩ lại đi, đừng phí công vô ích! ", 3, "Tư canh tâm thượng điền /False9", "Nhàn khan môn trung mộc /False9", "Ngũ nhạc các khâu sơn /True9");
end;

function True9()
	Talk(1,"","Chúc mừng muội đã qua 3 cửa thử thách, hãy đi tìm Sư muội <color=Red>Tạ Vân Lâu<color>! Cô ta đang ở <color=Red>lối vào Toàn Thiên Phá<color>.")
	Uworld36 = SetByte(GetTask(36),1,60)
	SetTask(36,Uworld36)
	AddNote("Tại Bán Sơn yêu gặp Hà Linh Phiêu, trả lời chính xác ba câu đối, qua cửa ải thứ ba ")
	Msg2Player("Tại Bán Sơn Yêu gặp Hà Linh Phiêu, trả lời chính xác ba câu đối, qua cửa ải thứ ba. Về Toàn Thiên Pha Nhập Khẩu của Bán sơn Yêu tìm Tạ Vân La sư muội tiếp nhận thử thách 'võ công'. ")
end;
