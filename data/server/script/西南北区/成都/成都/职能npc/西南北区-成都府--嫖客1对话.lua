-- 西南北区 成都府 嫖客1对话.lua　（方适：拳倾天下任务）
-- By: Dan_Deng(2004-05-24)

function main(sel)
	Uworld75 = GetTask(75)
	U75_sub1 = GetTask(52)
	if (Uworld75 == 10) and (U75_sub1 < 10)then		-- 任务中，接取子任务
		 if (HaveItem(384) == 1) then
			SetTask(52,10)
			AddNote("Nhiệm vụ Quyền khuynh thiên hạ: Đi Nhạn Đãng Sơn bắt bảy con nhện giùm Phương Thích ")
			Msg2Player("Nhiệm vụ Quyền khuynh thiên hạ: Đi Nhạn Đãng Sơn bắt bảy con nhện giùm Phương Thích ")
			Talk(1,""," Đại sư huynh đã cho phép thì phải làm mới được! Ta muốn tiện đây thử ngươi. Đi Nhạn Đãng sơn thay ta bắt bảy con nhện.")
		 else
		 	Talk(1,"","Ngay cả phong thư còn không có thì làm sao mà ta tin ngươi hả?")
		end
	elseif (Uworld75 == 10) and (U75_sub1 == 10) then		-- 子任务完成判断
		if (GetItemCount(86) >= 7) then
			for i = 1,7 do DelItem(86) end
			Talk(1,"","Đây đúng là con nhện mà ta cần. Hay quá hay quá! Ta cứ sợ ngươi đã gặp vấn đề gì rồi!")
			SetTask(52,20)
			AddNote("Nhiệm vụ quyền khuynh thiên hạ: Nhiệm vụ bắt 7 con nhiện đã hoàn thành. ")
			Msg2Player("Nhiệm vụ quyền khuynh thiên hạ: Nhiệm vụ bắt 7 con nhiện đã hoàn thành. ")
		else
			Talk(1,"","Việc mà ta giao cho ngươi có khó không?")
		end
	else
		Talk(1,"","Thấy ngươi cũng là một người thích luyện chữ, hôm nào rảnh rỗi thi thố một bữa nhé!")
	end
end;
