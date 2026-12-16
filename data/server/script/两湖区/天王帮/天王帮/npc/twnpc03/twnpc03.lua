--description: 天王帮右使杨湖　天王20级任务
--author: yuanlan	
--date: 2003/4/25
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-16)
-- by xiaoyang (2004\4\20)

Include("\\script\\global\\skills_table.lua")
Include("\\script\\global\\repute_head.lua")

function main()
	UTask_tw = GetTask(3)
	Uworld121 = GetTask(121)
--	if (UTask_tw == 70*256) and (Uworld121 == 245) then		-- 白名做完90级任务后又入了天王的，直接给技能
--		Talk(1,"","杨湖：小兄弟果然英雄出众，这里有天王秘笈一部，在你手中定能发扬光大。")
--  	AddMagic("破天斩")
--		AddMagic("追风诀")
--		AddMagic("追星逐月")
--   	Msg2Player("获得天王技能破天斩、追风诀、追星逐月")
--   	SetTask(121,255)
	if (GetSeries() == 0) and (GetFaction() == "天王帮") then
		if (UTask_tw == 20*256+50) and (HaveItem(92) == 1 ) then	-- 只检测道具，若道具丢失只要重打最后一个土匪就可重新打出。
			L20_prise()
		elseif (UTask_tw == 20*256) and (GetLevel() >= 20) then
			Say("Thám tử hồi báo: gần đây trên <color=Red>Vũ Lăng sơn<color> xuất hiện một nhóm <color=Red>Thổ Phỉ<color>,chuyên giả mạo các danh nghĩa của Thiên Vương bang để cướp của giết người, người dân nơi đây vô cùng oán giận. Sự việc này có liên quan đến danh dự của bổn môn. Ngươicó đồng ý đi đến đó xâm nhập vào sào huyệt bọn thổ phỉ không?", 2, "Thuộc hạ tận lực thi hành /L20_get_yes", "Thuộc hạ võ công thấp kém, sợ rằng gánh không được trọng trách này /L20_get_no")
		elseif (UTask_tw < 20*256) then								--尚未接20级任务
			Talk(1,"","Thiên Vương bang chúng ta danh tiếng lẫy lừng, nên thường có bọn xấu giả mạođệ tử bổn bang để làm việc xấu")
		elseif (UTask_tw > 20*256) and (UTask_tw < 20*256+80) then					--已经接到20级任务，尚未完成
			Talk(1,"","Bọn thổ phỉ đó thường xuất hiện ở <color=Red>Bạch Thủy Động<color> tại <color=Red>phía đông Vũ Lăng sơn<color>.")
		else					--已经完成20级任务，尚未出师（缺省对话）
			Talk(1,"","Thiên Vương Bang chúng ta và lão bá tánh gắn bó với nhau như môi với răng, nên ngươicần phải nhớ rằng tuyệt đối không được tự tiện dùng võ công để áp bức lão bá tánh, nhớ chưa?")
		end
	elseif (Uworld121 == 20) and (HaveItem(10) == 1) then
		Talk(7,"Uworld121_yanghu","Dương Hữu Sứ.","Các hạ dường như có gì khó nói, chẳng hay đã xảy ra việc gì?","à!... ở đây có một búi tóc của Tường Vi tiên tử, người hãy nhận đi!"," Hả! Mộ Tuyết? Cô ta làm sao?","Yên tâm! Hà cô nương chỉ hơi tiều tụy một chút!","Ta hiểu rồi!","Tiên Tử nhờ ta chuyển lời cho người rằng: trước tháng 7 nếu người không đến Thuý Yên gặp mặt cô ta, hai người từ đây về sau sẽ chẳng gặp mặt nhau nữa đâu")
	elseif(Uworld121 == 50 ) then
		Talk(8,"Uworld121_yanghu2","Làm sao? ","Ôi. Tường Vi Tiên Tử nhất định sẽ không hồi tâm chuyển ý ","Dương Hồ:... ","Nhưng mà cô ấy đã bảo ta đi tìm Khâu Anh, anh ta đã nói tường tận cho ta biết về kế hoạch của Côn Lôn phái ","Mộ Tuyết, nàng quả nhiên đã vì ta mà đi cầu xin tên gian xảo Khâu Anh, ta đã phụ nàng rồi. ","thật không gì có thể bù đắp chỗ trống đó sao? ","Đừng nói hôm qua đã cùng nhau hát ca vui vẻ, hôm nay ta lại cứ uống thêm rượu nồng, uống cho say sưa. Chuyện tóc xanh hay bạc là chuyện của năm mươi năm. Rút kiếm chém lên trời, mọi chuyện dễ như trở bàn tay. ","Người chơi:. ")
	else
		Talk(1,"","Nhân tâm tại giang hồ, chỉ có hoài bão lớn, bất kể ở nơi nào cũng giữ thân mình là thanh thiên bạch nhật, nếu như trong lòng mà còn nghĩ gì xấu xa bẩn thỉu thì bất kể đi đến đâu cũng bị người đời phỉ báng!")
	end
end;

function L20_get_yes()
	Talk(1,"","Bọn thổ phỉ đó thường xuất hiện ở <color=Red>Bạch Thủy Động<color> tại <color=Red>phía đông Vũ Lăng sơn<color>.")
	SetTask(3, 20*256+50)
	AddNote("Tại cửa vào điện Đông Thiên của Thiên Vương bang gặp Dương Hồ (218, 198) , nhận <color=red>nhiệm vụ Bạch Thủy Động<color>, đến động Bạch Thuỷ núi Võ Lăng diệt thổ phỉ. ")
	Msg2Player("Tại cửa vào điện Đông Thiên của Thiên Vương bang gặp Dương Hồ nhận nhiệm vụ đi đến động Bạch Thuỷ núi Võ Lăng diệt thổ phỉ ")
end;

function L20_get_no()
end;

function L20_prise()
	Talk(1,"","Ngươiđơn thân độc mã xông vào sào huyệt của bọn thổ phỉ vì dân trừ hại, làm thật tốt! Bổn toạ xem với tư chất của ngươi chỉ cần tập luyện một thời gian chắc chắn sẽ trở thành một nhân vật nổi tiếng vang danh thiên hạ!")
	DelItem(92)
	SetRank(45)
	SetTask(3, 30*256)
--	AddMagic(33)
	add_tw(30)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng bạn! Đã hoàn thành nhiệm vụ động Bạch Thuỷ được phong làm Thủ Trại Hản Tướng, sẽ được học võ công Tĩnh Tâm Quyết của Thiên Vương bang ")
	AddNote("Trở lại đảo Thiên Vương mang Cẩm Kì giao cho Dương Hồ hoàn thành nhiệm vụ động Bạch Thuỷ, được phong làm Thủ Trại Hãn Tướng ")
end;

function Uworld121_yanghu()
	Talk(6,"","Mộ Tuyết! Nàng hà tất phải như vậy chứ!","Hà Tiên Tử là tiên nữ khó mà tìm được ở nhân gian! Dương Hữu Sứ! Người cố mà giữ lấy nhé, hãy quên hết những sai lầm đã qua","Nếu sinh ra trong thời thái bình, thì ta đâu cần cái hư danh Thiên Vương Hữu sứ này làm gì chứ? Chỉ cần cùng cô ấy sống an bình ở Động Đình hồ. Nhưng đáng tiếc ngày nay thiên hạ lầm thanh, cảnh máu chảy liên miên, ta làm sao có thể bỏ mặc đệ tử trong bang mà không lo được chứ?",".....….","Gần đây nghe tin truyền rằng phái Côn Lôn có ý đồ tiến quân về phía Nam. Tại Động Đình hồ đã phát hiện ra tung tích của đệ tử phái Côn Lôn, e rằng trứơc tiên bọn họ sẽ mưu đồ hãm hại Thiên vương bang chúng ta, sự tồn vong của bổn bang đang gặp nguy hiểm, tại hạ không thể nảo đứng ngoài cuộc được, sự việc đã đến nước này ta sẽ tự mình Yên Thuý yên để nói rõ cho cô ấy biết","Cũng chỉ còn cách này thôi!")
	SetTask(121,30) --设置任务变量30
	DelItem(10)
	Msg2Player("Tham vọng lớn của Côn Lôn phái là muốn tiến công Thiên Bang phái, Dương Hồ không thể rời khỏi ")
	AddNote("Dương Hồ không có cách nào gặp mặt Hà Mộ Tuyết, nhờ ngươi khuyên cô ấy dùm ")
end

function Uworld121_yanghu2()
   if(GetTask(3) >= 70*256) and (GetTask(3) ~= 75*256) then			-- 是天王弟子或出师弟子
		Talk(2,"","Thật vất vả cho ngươiđã nói cho tại hạ biết kế hoạch xâm chiếm của phái Côn Lôn! Đây có một quyển mật tịch của Thiên Vương bang! Xin hãy nhận lấy!","Ta nhất định sẽ chuyên cần rèn luyện võ nghệ! Cùng với Dương Hữu Sứ bảo vệ giang sơn Tống triều!")
		if (HaveMagic(322) == -1) then		-- 必须没有技能的才给技能
			AddMagic(322,1)
		end
		if (HaveMagic(323) == -1) then		-- 必须没有技能的才给技能
			AddMagic(323,1)
		end
		if (HaveMagic(325) == -1) then		-- 必须没有技能的才给技能
			AddMagic(325,1)
   	end
   	Msg2Player("Học được kỹ thuật Phá Thiên Trảm, Truy Tinh Trục Nguyệt, Truy Phong Quyết của Thiên Vương bang ")
   	SetTask(121,255)
	else
		SetTask(121,245)
	end
	add_repute = ReturnRepute(30,95,4)			-- 声望奖励：最大30点，从100级起每级递减4%
	AddRepute(add_repute)
	Msg2Player("Nhiệm vụ hoàn thành, danh vọng của bạn được tăng lên "..add_repute.."điểm.")
	AddNote("Nhiệm vụ Bi Luyến Mộ Tuyết: Nói cho Dương Hồ biết kế hoạch xâm chiếm của Côn Lôn phái nhưng vẫn không có cách nào hàn gắn lại quan hệ giữa Hà Mộ Tuyết và Dương Hồ, nhiệm vụ hoàn thành. ")
end
