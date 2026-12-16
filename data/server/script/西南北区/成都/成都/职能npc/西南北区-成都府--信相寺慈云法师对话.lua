--西南北区 成都府 信相寺慈海大师对话
--author: yuanlan	
--date: 2003/3/6
-- Update: Dan_Deng(2003-08-12)

function main(sel)
	UTask_em = GetTask(1);
	if (UTask_em <10) then				--没有加入峨嵋派
		Talk(4, "", "Thí chủ! Xem dáng là người có luyện võ! Không biết có định đến Nga Mi hay Đường môn thỉnh giáo không?", "Nếu thật sự có ý đó, trước tiên xin nghe vài lời khuyên của lão nạp!", "Nga mi Thanh Hiểu sư thái và trụ trì của tự này là chỗ tri giao, bà từ bi với mọi người, sẽ không làm khó cho ngươi. Nhưng mấy đệ tử tục gia của họ võ công cao cường và rất ngạo mạn. Nếu như ngươi muốn lên núi Nga Mi, phải thông qua sự khảo nghiệm của họ mới đượ ", "Nói đến Thục Nam trúc Hải đường môn, lão nạp khuyên ngươi đừng đi! Người trong đường môn hành sự bí hiểm, chính tà lẫn lộn, bên trong rất là nghiêm ngặt, muốn xông vào Trúc Hải, e rằng lành ít dữ nhiều!")
	elseif (UTask_em == 40*256+50) then 		--峨嵋派40级任务
		UTask_emsub02 = GetByte(GetTask(29),2)
		if (UTask_emsub02 == 0) then 
			Say("A di Đà phật! Thì ra là nữ hiệp của Nga Mi phái. Phật lý của chưởng môn Thanh hiểu sư thái quý phái rất cao thâm, nhưng trình độ phật học của đệ tử môn hạ cũng không kém, lão tăng không tự lượng sức, muốn thỉnh giáo, thỉnh giáo!", 2, "Mời đại sư chỉ bảo /L40_V2_Q1", "Vãn bối còn bận việc khác nữa /no")
		elseif (UTask_emsub02 == 3) then
			L40_V2_Q1()
		elseif (UTask_emsub02 == 5) then
			L40_V2_Q2()
		elseif (UTask_emsub02 == 7) then
			L40_V2_Q3()
		else
			if (HaveItem(167) == 0) then
				AddEventItem(167)
				Talk(1,"","Nữ hiệp quả không hổ danh đệ tử Nga Mi. Ưng Tình Hộ Thân phù đây! Xin nhận lấy!")
			else
				Talk(1,"","Trình độ Phật học của đệ tử Nga Mi không kém gì võ học! Lão tăng bội phục!")
			end
		end
	elseif ((UTask_em == 50*256+50) and (HaveItem(23) == 1)) then		--峨嵋派50级任务
		Talk(5, "","Từ Vân Pháp sư:A Di Đà Phật! Nữ hiệp có gì chỉ giáo?","Tại hạ theo lệnh sư tôn, biếu lễ vật cho quý tự, làm phiền đại sư hỏi Phương trượng Từ Hải của quý tự một tiếng.","Đa tạ ý tốt của tôn sư,chẳng qua bần tăng không biết Phương trượng hiện giờ ở đâu, đang lo lắng cho sự an nguy của ông ấy.","Không biết xảy ra chuyện gì?","Thật là kỳ lạ! Phương trượng sáng nay sau khi nhận được một phong thư thì đi vào hậu viện, đến bay giờ vẫn chưa thấy ra, cũng không biết đã xảy ra chuyện gì.")
		SetTask(1, 50*256+60)
		AddNote("Sau khi trò chuyện với Từ Vân Pháp sư ở Tín Tướng tự Thành Đô, được biết Từ Hải đại sư đã đi vào địa đạo hậu viện. ")
		Msg2Player("Sau khi trò chuyện với Từ Vân Pháp sư, được biết phương trượng Từ Hải đại sư đã đi vào địa đạo hậu viện. ")
	elseif (UTask_em == 50*256+60) then
		Talk(1,"","Thật là kỳ lạ! Phương trượng sáng nay sau khi nhận được một phong thư thì đi vào hậu viện, đến bay giờ vẫn chưa thấy ra, cũng không biết đã xảy ra chuyện gì.")
	elseif (UTask_em >= 50*256+80) and (GetFaction() == "峨嵋派") then
		Talk(1,"","Đa tạ nữ hiệp cứu Phương trượng! Nữ hiệp Nga Mi quả là danh bất hư truyền.")
	elseif (UTask_em == 70*256) then
		Talk(1,"","Nữ hiệp ngày sau hành tẩu giang hồ, có gì cần trợ giúp thì xin cứ nói, bần tự sẽ hết lòng giúp đỡ.")
	else
		Say("Lâu rồi không gặp, Thanh Hiểu Sư Thái vẫn bình an chứ? ")	--加入峨嵋派后的非任务对话
	end
end;

function no()
	Talk(1,"","Vậy bần tăng không làm phiền nữ hiệp nữa.")
end;

function L40_V2_Q1()
	Say("Phật giáo truyền nhập trung thổ từ triều đại nào?", 4, "Chiến quốc /f1", "Đời Hán /L40_V2_Q2", "Đời Đường /f1", "Đời Minh /f1")
end;

function f1()
	Say("A Di Đà Phật! Xem ra nữ thí chủ không hiểu sâu sắc phật học. ")
	SetTask(29, SetByte(GetTask(29),2,3))
end;

function L40_V2_Q2()
	Say("Tốt lắm! Nữ hiệp có biết Cao tăng từ Đường triều đến Thiên Trúc thỉnh kinh là ai không?", 4, "Biện Cơ /f2", "Kiếm Chân /f2", "Nhất Hành /f2", "Huyền Trang /L40_V2_Q3")
end;

function f2()
	Say("Nữ hiệp có nhớ sai không?", 0)
	SetTask(29, SetByte(GetTask(29),2,5))
end;

function L40_V2_Q3()
	Say("Hay lắm! Quý phái ở Nga mi sơn là một trong bốn thiên hạ tứ đại phật sơn. Nữ hiệp có biết là môn phái nào không thuộc tứ đại Phật sơn không?", 4, "Phổ Đà sơn /f3", "Cửu Hoa sơn /f3", "Tung sơn /L40_V2_prise", "Ngũ Đài sơn /f3")
end;

function f3()
	Say("Lẽ nào tôn sư chưa dạy qua cho các đệ tử sao?", 0)
	SetTask(29, SetByte(GetTask(29),2,7))
end;

function L40_V2_prise()
	Talk(1,"","Trình độ Phật học của đệ tử Nga Mi không kém gì võ học! Lão tăng bội phục! Nữ hiệp quả không hổ danh đệ tử Nga Mi. Ưng Tình Hộ Thân phù đây! Xin nhận lấy!")
	AddEventItem(167)
	SetTask(29, SetByte(GetTask(29),2,10))
	AddNote("Lấy được Ưng Tình Hộ Thân Phù ở chỗ Từ Vân pháp sư Tín Tướng tự tại Thành Đô. ")
	Msg2Player("Được Ưng Tình Hộ Thân Phù. ")
end;
