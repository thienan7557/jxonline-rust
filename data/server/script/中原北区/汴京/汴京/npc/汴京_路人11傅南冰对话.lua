-------------------------------------------------------------------------
-- FileName		:	汴京_路人11傅南冰对话.lua
-- Author		:	xiaoyang
-- CreateTime	:	2004-12-28 15:22:45
-- Desc			:	中原北区 汴京府 路人11傅南冰对话
-------------------------------------------------------------------------


function main(sel)
	Uworld75 = GetTask(75)
	U75_sub4 = GetTask(55)
	if (Uworld75 == 10) and (U75_sub4 < 10) then		-- 任务中，接取子任务
		if (HaveItem(384) == 1) then
			SetTask(55,10)
			AddNote("Nhiệm vụ Quyền khuynh thiên hạ: đến Dương Châu mua Kim Lăng Xuân cho Phó Nam Băng.")
			Msg2Player("Nhiệm vụ Quyền khuynh thiên hạ: đến Dương Châu mua Kim Lăng Xuân cho Phó Nam Băng.")
			Talk(1,""," Thời buổi này còn học võ công để làm gì? ầy! Muốn học cũng được!Đi Dương châu mua giúp ta Kim Lăng Xuân nhé.")
		else
		 	Talk(1,""," Ngay cả một phong thư cũng không có, chỉ nói miệng không thì làm sao ta có thể tin ngươi được?")
		end
	elseif (Uworld75 == 10) and (U75_sub4 == 10) then		-- 子任务完成判断
		if (HaveItem(77) == 1) then
			DelItem(77)
			SetTask(55,20)
			AddNote("Nhiệm vụ Quyền khuynh thiên hạ: hoàn thành việc mua rượu")
			Msg2Player("Nhiệm vụ Quyền khuynh thiên hạ: hoàn thành việc mua rượu")
			Talk(1,"","Hà! Rượu 'Kim Lăng Xuân' này ngon tuyệt! Được! Ta đồng ý! ")
		else
			Talk(1,"","Kim Lăng Xuân vẫn còn chưa mua về sao?")
		end
	else
		Talk(1,"","Hôm nay có rượu ta uống cho say, chẳng cần biết ai làm thiên tử ai làm quân thần ")
	end
end;
