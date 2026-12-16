--description: 天王帮渔妇荷嫂
--author: yuanlan	
--date: 2003/4/28
-- Update: Dan_Deng(2003-08-16)
-- T2-rest: cắt Include/hook sự kiện xuân 2008 findnpctask (allbrother_0801_*, cần GetLocalDate chưa cài)
function main()
	UTask_tw = GetTask(3)
	if (UTask_tw == 40*256+50) then 		--40级任务
		UTask_tw40sub = GetTask(14)
		if (UTask_tw40sub == 3) then		-- 子任务启动
			Talk(1,"","Chồng ta đã ra sông bắt cá rồi, gần sắp trở về. Ông ta thích ăn canh Ngân Nhĩ Liên Tử nhất. Nhưng không may là hạt sen trong ngày ta đã dùng hết cả rồi, ta đang bận giặt đồ, ngươicó thể đi đến tiệm tạp hoá ở Ba Lăng huyện mua về một ít hạt sen không được không?")
			SetTask(14, 5)
			AddNote("Tại Thuỷ Trại ở đảo Thiên Vương gặp được ngư phụ Hà Tẩu giúp bà ta đến tiệm tạp hoá ở Ba Lăng huyện, mua về một ít Liên Tử ")
			Msg2Player("Tại Thuỷ Trại ở đảo Thiên Vương gặp được ngư phụ Hà Tẩu giúp bà ta đến tiệm tạp hoá ở Ba Lăng huyện, mua về một ít Liên Tử ")
		elseif (UTask_tw40sub == 5) then
			if (HaveItem(148) == 1) then		-- 子任务完成
				Talk(1,"","Cảm ơn ngươiđã mua giúp ta mua hạt sen về, 3 qua trứng gà này tặng xin tặng ngươi")
				DelItem(148)
				AddEventItem(149)
				Msg2Player("Nhận được 3 quả trứng ")
				SetTask(14, 7)
				AddNote("Mang Liên Tử giao cho Hà tẩu, nhận được 3 quả trứng ")
			else
				Talk(1,"","Hãt sen có bán tại tiệm tạp hoá ở Ba Lăng huyện")
			end
		elseif (UTask_tw40sub == 7) then
			if (HaveItem(149) == 0) then
				AddEventItem(149)
				Talk(2,"","Hà tẩu! Ta không cẩn thận đã đánh rơi mất những quả trứng của tẩu rồi, tẩu có thể cho ta lại mấy quả nữa được không?","Xem thấy ngươi rất lo lắng, ở đây còn có 3 quả trứng, ta tặng ngươi!")
			else
				Talk(1,"","Canh Ngân Nhĩ Liên Tử nấu gần xong rồi, sao vẫn chưa thấy lão ta về chứ?")
			end
		elseif (UTask_tw40sub == 0) then
			Talk(1,"","Ai có thể giúp ta đi mua hạt sen về thì tốt quá ")
		else
			Talk(1,"","Chồng ta sao bây giờ vẫn chưa về nữa?")
		end
	else
		if (random(0,1) == 0) then
			Talk(1,"","Chồng ta là một người chất phác, đến bây giờ vẫn còn là một phó đạo lĩnh. Không biết khi nào mới có thể nờ mày nở mặt!")
		else
			Talk(1,"","Trong các hộ pháp của bổn bang, Lộ lão hộ pháp đối với các thuộc hạ là độ lượng nhất, Hạ hộ pháp là ít nói nhất, Vương tiền sứ là người bộc trực nhất, Dương Hữu sứ là người thông minh sáng suốt nhất,")
		end
	end
end;
