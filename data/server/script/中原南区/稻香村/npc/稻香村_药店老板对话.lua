--description: 新手村_药店老板
--author: wangzg	
--date: 2003/7/18
--modify wangzg 2003/7/21 17:00
--update 2003/7/28 yuanlan
-- Update: Dan_Deng(2003-08-07)

Include("\\script\\global\\timerhead.lua")

function main()
	UTask_world38 = GetTask(66)
	if (UTask_world38 == 1) then		--已接任务
  		Say("Ông nội Tiểu Lan là khách quen, ông ta cần thuốc Xạ Hương Hổ Cốt Cao, 750 lượng 1 lọ, nếu có 2 loại nguyên liệu Xạ Hương và Hổ cốt, ta sẽ bốc thuốc miễn phí cho.", 4, "Mua trực tiếp/buy", "Tìm nguyên liệu/source", "Mua loại thuốc khác/yes","Để ta suy nghĩ lại!/no")
	elseif (UTask_world38==2) then
		if (HaveItem(185) == 1) and (HaveItem(142) == 1) then
			if (GetTimerId() > 0) then		-- 另有计时器在运行中
				Talk(1,"","Ngươi đang mang nhiệm vụ cấp bách như thế, mà còn chạy lung tung à?")
				return
			end
			SetTimer(0.5 * CTime * FramePerSec, 6)									--开启计时器：半个时辰 * 时辰长 * 帧数
			Talk(2, "", "Ông chủ! Ta đã tìm được Hổ cốt và Xạ hương.", "Hai loại dược liệu này đều có, nữa giờ sau ngươi quay lại lấy!")
			SetTask(66,3)
			DelItem(185)
			DelItem(142)
			AddNote("Sau khi tìm đủ nguyên liệu phải đợi nửa tiếng sau mới chế được thuốc.")
			Msg2Player("Sau khi tìm đủ nguyên liệu phải đợi nửa tiếng sau mới chế được thuốc.")
		else
  			Say("Nếu ngươi có thể tìm được 2 nguyên liệu Xạ hương và Hổ cốt, ta sẽ bốc thuốc miễn phí cho ngươi.", 3, "mua trực tiếp Xạ Hương Hổ Cốt Cao!/buy","Giao dịch/yes", "Không giao dịch/no")
		end
	elseif (UTask_world38 == 3) then				-- 为计时器容错加入手动超时处理
		i = 0
		if GetTimerId() == 6 then i = floor(GetRestTime() / FramePerSec) end
		if (i > 0) then
			Say("Thời gian chưa đủ, thuốc chưa làm xong được, ngươi phải chờ đợi thêm."..i.."giây.", 3, "Ta không muốn đợi nữa, để mua trực tiếp cho rồi!/buy","Ta muốn giao dịch/yes", "Vậy thôi đi/no")
		else
			StopTimer()						--结束计时
			W66_getitem()
		end
	elseif (UTask_world38 == 4) then		-- 计时器已到时
		W66_getitem()
	else
		Say("Ngươi đã ăn 5 cốc tạp lương, không phát hỏa nhức đầu mới lạ! Chỗ ta tuy nhỏ nhưng tuyệt đối không thiếu thứ gì! Ngươi có muốn mua ít thuốc không?", 2, "Giao dịch/yes", "Không giao dịch/no")
	end
end;

function buy()
  	if (GetCash() < 750) then
  		Talk(1,"","Không có tiền thì không thể mua thuốc.")
  	else
  		Pay(750)
  		AddEventItem(186)
  		Msg2Player("Có được Xạ Hương Hổ Cốt Cao.")
  		SetTask(66,5)
  		AddNote("Mua được Xạ Hương Hổ Cốt Cao.")
  		Msg2Player("Mua được Xạ Hương Hổ Cốt Cao.")
		if (GetTimerId() == 6) then			-- 正在合药计时中
			StopTimer()
		end
  	end
end

function source()
-- Say("药店老板：如果你能弄到麝香和虎骨两种原料，我也可以免费帮你合药。", 0)		--好象是重复了。
SetTask(66,2)
AddNote("Cần hai loại nguyên liệu là Xạ Hương và Hổ Cốt để chế thuốc.")
end

function W66_getitem()
	AddEventItem(186)
	Msg2Player("Nhận được Xạ Hương Hổ Cốt Cao.")
	SetTask(66,5)
--	StopTimer()
	AddNote("Nhận được Xạ Hương Hổ Cốt Cao.")
end

function yes()
Sale(99, 1)	-- [09/10/2026] ban giong Quan Nhu Quan Tong Kim (cu: Sale(91));   			--弹出交易框
end;

function no()
end;
