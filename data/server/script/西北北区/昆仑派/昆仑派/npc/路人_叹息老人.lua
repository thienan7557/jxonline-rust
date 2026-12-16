-- 昆仑 仆役 叹息老人 20级任务
-- by：Dan_Deng(2003-07-30)
-- by: xiaoyang(2004\4\20) 私换秘笈任务（昆仑90级任务）

Include("\\script\\global\\skills_table.lua")
Include("\\script\\global\\repute_head.lua")

Include("\\script\\item\\skillbook.lua")

function main()
	UTask_kl = GetTask(9)
	Uworld130 = GetTask(130)
	Uworld31 = GetByte(GetTask(31),2)
	if (GetSeries() == 4) and (GetFaction() == "昆仑派") then
		if ((UTask_kl == 20*256+10) and (HaveItem(7) == 1)) then		--20级任务进行中
			Talk(1,"L20_prise","Đại gia! Xương đầu Lạc Đà này có phải của ông không?")
		elseif ((UTask_kl == 20*256) and (GetLevel() >= 20)) then		--20级任务
			Talk(4,"L20_get","Cái xương đầu Lạc Đà của lão bị mất rồi, bây giờ phải làm gì đây? Hừm! Nhất định bị kẻ nào lấy cắp rồi!","Đại gia! Ông cần xương đầu Lạc Đà để làm gì?","Ngươi mới đến đúng không? Thảo nào mà ta cũng không biết là ai. Ta chính là Thán Tức Lão Nhân! Chưởng môn đang luyện 1 chiêu tuyệt thế võ công, đang cần 1 lượng lớn xương đầu Lạc Đà, bây giờ bị kẻ nào đánh cắp rồi, Chưởng môn mà chất vấn, cái thân già của ta chắn không bảo toàn được! Phải làm sao đây? Bây giờ phải làm sao đây?","Sao không xuống núi để mua")
		else
			Talk(1,"","Bạch thủ tương tri do an kiếm, chu môn tiên đạt tiếu đàm quan")
		end
	elseif (Uworld130 < 10) and (GetLevel() >= 90) and (GetReputeLevel(GetRepute()) >= 5) and (GetFaction() ~="昆仑派") and (Uworld31 ==127) then
		Talk(8,"Uworld130_get","Lão hán này gương mặt chằn chịt sẹo, cực kỳ xấu xí, mỗi ngày đều quét lá rụng bên trong Côn Lôn phái, rất ít nói chuyện, như thể đằng sau che giấu những chuyện không thể cho ai biết được. Nghe đâu lão chính là Thán Tức Lão Nhân - Chưởng môn của đời trước","Lão tiền bối!","Lão tiền bối?...Đã rất lâu không còn ai gọi ta như thế nữa. ","Ta nghe nói...lão chính là Chưởng môn đời trước của Côn Lôn","Đó là chuyện của rất nhiều năm trước rồi, không nhắc tới nữa.","Vãn bối nghe đại danh của tiền bối,đến đây thỉnh giáo!","Haha! Ngươi vẫn cho rằng Côn Lôn bây giờ vẫn còn là 1 đám người rời rạc tranh giành quyền lực lẫn nhau sao?","Vậy thì như thế nào?")
	elseif (Uworld130 == 20)then
		Talk(8,"Uworld130_help","Đã thấy gì chưa?","Chưa thấy gì cả! ","Hiện tại Côn Lôn phái vẫn tồn tại những tên nhỏ nhặt soi mói như thế, ngươicần gì phải kết nhóm với đám người đó!","Vãn bối nghe nói bọn họ hình như đang trao đổi Cuồng Phong Sậu Điện và Ngũ Lôi Chánh Pháp gì đó","Bi kịch năm xưa giờ đã lặp lại! Lão phu cũng vì năm xưa tuần tự truyền hết tuyệt chiêu cho 3 đồ đệ, gây cho chúng nghi kỵ lẫn nhau, nên họp sức lại phế ta. Bây giờ …ầy!","Loại đồ đệ vô sỉ như thế, không nên để tâm đến làm gì. Cứ để bọn chúng tự sinh tự tàn.","Bất luận thế nào, lão phu cũng là một thành viên của Côn Lôn. Nhưng lão phu không tiện ra tay, có thể nhờ tiểu hiệp đây giúp chuyện này không? Lão phu cảm kích vô cùng, Côn Lôn cũng sẽ tốt hơn trong vài năm tới!","Được thôi!")
   elseif (Uworld130 == 40) and (GetFaction() ~= "昆仑派") then
   	Talk(4,"Uworld130_finish","Tiền bối! Ta đã giúp ông dạy dỗ 2 tên này. Nhưng chỉ sợ mấy tên tiểu tốt này bản chất khó thay đổi, cũng xin tiền bối ra tay dạy dỗ! ","Võ công của ta toàn bộ không còn, đã xem như người tàn phế ","Sao?","Những chuyện cũ cũng không nên nhắc lại làm gì ")
   elseif (Uworld130 > 10) and (Uworld130 < 40)then
   	Talk(1,"","Côn Lôn mệnh đồ nhiều trắc trở, nếu được các vị ra tay giúp đỡ, lão phu thật sự cảm kích vô cùng! ")
	else
		Talk(1,"","Lão già rồi! Cũng không còn hữu dụng nữa!")
	end
end;

function L20_get()
	Say("Mua? Tất nhiên là không thể mua được! Cái xương đầu này ta phải phí mất rất nhiều sức lực mới tìm được, lần này bị đánh cắp thì ta chết chắc rồi",2,"Người không cần phải lo lắng, ta sẽ giúp người tìm lại cái xương đầu lạc đà này. /L20_get_yes","Vậy thì không còn cách nào cả /L20_get_no")
end;

function L20_get_yes()
	Talk(1,"","Ngươi đúng là hiệp khách tốt bụng, chỉ cần ngươi tìm được xương đầu lạc đà, ta sẽ tiến cử ngươi trước mặt Chưởng môn để trở thành đệ tử cấp 20")
	SetTask(9,20*256+10)
	AddNote("Nhận nhiệm vụ cấp 20, tìm lại xương đầu lạc đà bị đánh mất. ")
	Msg2Player("Nhận nhiệm vụ cấp 20, tìm lại xương đầu lạc đà bị đánh mất. ")
end;

function L20_get_no()
end;

function L20_prise()
	Talk(1,"","Đây rồi! Đây rồi! Rất cảm ơn ngươi! Ta nhất định sẽ tiến cử ngươi với Chưởng môn")
	DelItem(7)
	SetTask(9,30*256)
	SetRank(21)
--	AddMagic(174)
	add_kl(30)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng bạn! Đã được thăng cấp thành Côn Lôn phái Tử Vi Hộ Pháp, học được Ky Bán phù. ")
	AddNote("Tìm được xương đầu lạc đà, giao cho Thán Tức Lão Nhân, hoàn thành nhiệm vụ. Thăng cấp thành Tử Vi hộ pháp ")
end;

function Uworld130_get()
	if (GetCamp() == 0) and (GetTask(75) < 255) then		-- 白名未学野球拳的，不允许接任务
		Talk(1,"","Yếu đuối không có sức như ngươi nói nhiều cũng vô ích! Đi đi!")
	else
		Say("Nếu ngươi thực sự muốn học, thì trước hết đi ra phía sau ngọn núi, chỉ cần nhìn qua sẽ biết!",2,"Đi thì đi /Uworld130_yes","Người muốn dạy thì dạy, không dạy thì thôi. /Uworld130_no")
	end
end

function Uworld130_yes()
	SetTask(130,10)
	Msg2Player("Thán Tức Lão Nhân muốn bạn đi vòng vòng ra phía sau núi. ")
	AddNote("Thán Tức Lão Nhân muốn bạn đi vòng vòng ra phía sau núi. ")
end

function Uworld130_no()
end

function Uworld130_help()
	SetTask(130,30)
	Msg2Player("Thán Tức Lão Nhân muốn bạn ngăn chặn nội chiến, bạn đáp ứng. ")
	AddNote("Thán Tức Lão Nhân muốn bạn ngăn chặn nội chiến, bạn đáp ứng. ")
end

function Uworld130_finish()
	if(GetTask(9) >= 70*256) and (GetTask(9) ~= 75*256) then
		Talk(4,"","ở đây có 1 quyển bí kíp của Côn Lôn, ngươi hãy theo đó mà tập luyện","Đây là…?","Chỉ hy vọng ngươi nghiêm túc luyện tập, lúc Côn Lôn gặp nguy khó, có thể ra tay yểm trợ, là lão già này đã mãn nguyện lắm rồi. ","Vãn bối tuân lệnh")
		if (HaveMagic(372) == -1) then		-- 必须没有技能的才给技能
			AddMagic(372,1)
		end
		if (HaveMagic(375) == -1) then		-- 必须没有技能的才给技能
			AddMagic(375,1)
		end
		if (HaveMagic(394) == -1) then		-- 必须没有技能的才给技能
			AddMagic(394)
		end
		CheckIsCanGet150SkillTask()
		Msg2Player("Học được kỹ năng Côn Lôn Ngạo Tuyết Tiếu Phong, Lôi Động Cửu Thiên, Túy Tiên Tá Cốt ")
 		SetTask(130,255)
	else
	   SetTask(130,245)  --获得声望的设置变量245
	end
   add_repute = ReturnRepute(30,100,4)			-- 声望奖励：最大30点，从100级起每级递减4%
   AddRepute(add_repute)
   Msg2Player("Hóa giải một cuộc nội chiến, hoàn thành nhiệm vụ. Danh vọng của bạn tăng thêm "..add_repute.."điểm.")  
   AddNote("Hóa giải một cuộc nội chiến, hoàn thành nhiệm vụ. ")
end
