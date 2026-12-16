--description: 武当派徐岱岳　武当30级任务
--author: yuanlan	
--date: 2003/5/14
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-17)

Include("\\script\\global\\skills_table.lua")
Include("\\script\\global\\timerhead.lua")
Include("\\script\\global\\repute_head.lua")

function main()
	UTask_wd = GetTask(5)
	Uworld50 = GetTask(50)
--	Uworld31 = GetByte(GetTask(31),1)
	if (GetSeries() == 4) and (GetFaction() == "武当派") then
		if (UTask_wd == 30*256) and (GetLevel() >= 30) then
			for i = 1,GetItemCount(133) do DelItem(133) end
			Talk(2, "L30_get", "Ngươi ở Võ Đang học võ cũng được nhiều ngày rồi, ta muốn thử võ công của ngươi, xem ngươi có tiến bộ chưa.", "Phương pháp cụ thể là ta muốn ngươi trong một thời gian nhất định, hãy đến Phục Ngưu sơn lấy 5 cây Họa Mi thảo, nếu quá thời gian quy định hoặc số lượng không đủ thì coi như ngươi thất bại.")
--		为计时器错误打补丁，变量值为35、学会了纯阳心法(156)、武当剑法(151)的也可以接30级任务（已取消）
--		elseif  (UTask_wd == 35) and (HaveMagic(156) >= 0) and (HaveMagic(151) >= 0) and (GetLevel() >= 30) then
--			for i = 1,GetItemCount(133) do DelItem(133) end
--			Talk(2, "L30_get", "徐岱岳：你想再度尝试画眉草的考验，很好。", "在规定时间里，到伏牛山上采回五株画眉草，如果超过规定时间或者采的数目不够，都算失败。")
		elseif (UTask_wd == 30*256+20) then
			Say("Ngươi đã lấy 5 cây Họa Mi thảo chưa?",2,"Đã hái đủ hoa/L30_finish_yes","Vẫn chưa đủ/L30_finish_no")
		elseif (UTask_wd == 30*256+50) then 						--计时已到
			L30_fail()
		elseif (UTask_wd > 30*256) and (UTask_wd < 40*256) then					--已经接到30级任务，尚未完成
			L30_finish_no()
--			Talk(1,"","徐岱岳：你要在<color=Red>二十四个时辰<color>里去<color=Red>伏牛山<color>采回<color=Red>五株画眉草<color>，已经只剩"..GetRestCTime(2).."了，你要抓紧啊！")
		else					--已经完成30级任务，尚未出师（缺省对话）
			Talk(1,"","Võ công bổn phái rất chú trọng việc tu luyện nội công, di chuyển linh hoạt, nhưng không xem thấp nội công thuần khiết, cũng phát huy trong đó không ít uy lực chân chính.")
		end
--	elseif (Uworld50 < 10) and (GetLevel() >= 50) and (GetReputeLevel(GetRepute()) >= 4) then		-- 点醒徐中原任务，启动
		--		Talk(3,"Uworld50_get","徐岱岳：中原，不是为父有所成见，那白莹莹心如蛇蝎，阴险毒辣，绝非良偶。","徐中原：爹，你没有和莹莹见过面，光凭江湖传言就这样把人家给量死了，其实莹莹她真的是出淤泥而不染的好姑娘，绝非人们口中所说的那样。","玩家：徐前辈，您且别心急，徐少侠让我来劝劝吧。")
	elseif (Uworld50 == 30) then
		Talk(2,"","Yêu nữ Bạch Doanh Doanh dùng lời đường mật để lừa gạt ngươi rồi đó!"," Bây giờ ta cũng chỉ bán tín bán nghi, không hoàn toàn tin tưởng cô ta. Nếu cô ấy đúng là chân thật, chúng ta nên cho cô ta cơ hội mới được")
	elseif (Uworld50 == 50) then		-- 奖励2，任务完成
		Talk(1,"U50_Prise2","Hừ! Ta đã sớm nói tên yêu nữ này không phải người tốt quả nhiên như vậy!Không biết cảm ơn ngươi thế nào. Được! Để ta chỉ ngươi 2 chiêu tuyệt kiếm nhé!")
	elseif (UTask_wd >= 70*256) then							--已经出师
		Talk(1,"","Bảo kiếm phong tùng ma lệ xuất mai hoa hương tự khổ hàn lai muốn trở thành cao thủ đổ mồ hôi hơn ngươì khác thật nhiều.")
	else
		Talk(1,"","Đạo học võ, có tư chất tốt nhưng không cần cù luyện tập cũng không thể trở thành cao thủ.")
	end
end;

function L30_get()
	Say("Ngươi có tự tin nhận nhiệm vụ lần này không?", 2, "Không thành vấn đề!/L30_get_yes", "Đệ tử năng lực kém cõi, e khó hoàn thành nhiệm vụ này/L30_get_no")
end;

function L30_get_yes()
	i = GetTimerId()
	if (i > 0) and (i ~= 2) then		-- 另有计时器在运行中，并且不是此任务
		Talk(1,"","Ngươi đang mang nhiệm vụ cấp bách như thế, mà còn chạy lung tung à?")
		return
	end
	Talk(1,"","Hay lắm! Bây giờ bắt đầu tính thời gian, nội trong <color=Red>72 giờ<color> lên <color=Red>Phục Ngưu sơn<color> hái về <color=Red>5 cây Họa Mi thảo<color>, đi đi!")
	StopTimer()
	SetTimer(72 * CTime * FramePerSec, 2)										--开启计时器:72个时辰 * 时辰长 * 帧数
	SetTask(5, 30*256+20)
	AddNote("Gặp Từ Đại Nhạc tiếp nhận nhiệm vụ, nội trong 72 giờ đến Phục Ngưu sơn đông hái về 5 cây Họa mi thảo.")
	Msg2Player("Gặp Từ Đại Nhạc tiếp nhận nhiệm vụ, nội trong 72 giờ đến Phục Ngưu sơn đông hái về 5 cây Họa mi thảo.")
end;

function L30_get_no()
	Talk(1,"","Ta sẽ cố gắng hết mức!")
end;

function L30_finish_yes()
	if (GetItemCount(133) >= 5) then 
		L30_prise() 
	else
		Talk(1,"L30_finish_no","Ngươi vẫn chưa lấy đủ 5 cây!")
	end
end;

function L30_finish_no()
	if (GetRestSec(2) > 0) then
		Talk(1,"","Ngươi hiện chỉ còn thời hạn là "..GetRestCTime(2).."thôi, mau tranh thủ thời gian đi!")
	else
		i = GetTimerId()
		if (i == 2) or (i == 0) then
			StopTimer()
		end
		L30_fail()
	end
end;

function L30_prise()
	for i = 1,GetItemCount(133) do DelItem(133) end
	if (GetTimerId() == 2) then			-- 正在任务计时中
		StopTimer()					--结束计时
	end
	Talk(1,"","Xem ra võ công của ngươi qua nhiên tiến bộ rất mau! Thật đáng mừng! ")
	SetRank(10)
	SetTask(5, 40*256)
--	AddMagic(164)
--	AddMagic(158)
	add_wd(40)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng bạn! Bạn được phong là Tuần Sơn Đạo Nhân! Học được võ công Võ Đang phái là Bát Cập Nhi Phục, Kiếm Phi Kinh Thiên.")
	AddNote("Trong thời gian quy định quay về Thập Phương Điện, đưa 5 cây Họa mi thảo cho Từ Đại Nhạc, hoàn thành nhiệm vụ Họa mi thảo, thăng làm Tuần Sơn Đạo Nhân.")
end;

function L30_fail()
	for i = 1,GetItemCount(133) do DelItem(133) end
	SetTask(5, 30*256)
	AddNote("Vượt quá thời gian quy định, nhiệm vụ Họa mi thảo đã thất bại.")
	Msg2Player("Vượt quá thời gian quy định, nhiệm vụ Họa mi thảo đã thất bại.")
	Talk(1,"","Thời gian đã hết! Ngươi khiến ta quá thất vọng! Bình thường có phải ngươi lười tập luyện không? Nhất định phải siêng năng luyện tập mới thành!Khi nào chuẩn bị tốt rồi,thì có thể đến tìm ta.")
end;

function Uworld50_get()
	SetTask(50,10)
	Msg2Player("Tiếp nhận nhiệm vụ: Thức tỉnh Từ Trung Nguyên không nên mê muội vì yêu nữ Bạch Doanh Doanh.")
	AddNote("Tiếp nhận nhiệm vụ: Thức tỉnh Từ Trung Nguyên không nên mê muội vì yêu nữ Bạch Doanh Doanh.")
end

function U50_Prise2()
	SetTask(50,255)
	AddProp(1)
	AddEng(1)
	Task88_4 = GetByte(GetTask(88),4) + 1
	if (Task88_4 > 255) then Task88_4 = 255 end
	Task88 = SetByte(GetTask(88),4,Task88_4)
	SetTask(88,Task88)			-- 记录任务得内功点总数

	Msg2Player("Nhờ sự chỉ điểm của Từ Đại Nhạc, nội lực của bạn đã thăng lên 1 điểm. Nhiệm vụ thức tỉnh Từ Trung Nguyên đã hoàn thành.")
	AddNote("Hoàn thành nhiệm vụ thức tỉnh Từ Trung Nguyên.")
end

function no()
end
