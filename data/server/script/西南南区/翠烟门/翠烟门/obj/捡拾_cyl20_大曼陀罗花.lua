-- 任务物品 大曼陀罗花 翠烟20级任务
-- by：Dan_Deng(2003-07-26)

Include("\\Script\\Global\\TimerHead.lua")

function main()
	UTask_cy = GetTask(6)
	if (GetSeries() == 2) and (GetFaction() == "翠烟门") and (UTask_cy >= 20*256+10) and (UTask_cy < 30*256) then		--翠烟20级任务中才能捡此道具
		i = 0
		-- M-obj3: GetTimerId is not implemented; derive from the role timer this script arms (id 8).
		if GetRestTime() > 0 then i = 8 end
		if (i ~= 0) and (i ~= 8) then		-- 另有计时器在运行中
			Talk(1,"","Ngươi đang mang nhiệm vụ cấp bách như thế, mà còn chạy lung tung à?")
			return
		end
		SetPropState()
		AddEventItem(1)
		Msg2Player("Hái một bông hoa Đại Man Đà La. ")
		if (i == 0) then									-- 尚未中毒则让他中毒
			SetTimer(3 * CTime * FramePerSec, 8)									--计时器定为半小时（3个时辰）
			SetTask(6,20*256+20)				-- 变量置为中毒第一阶段
--			PutMessage("你感到手中一阵麻庠，已经中毒了。")
			Msg2Player("Bạn cảm thấy tay bị tê liệt, đã trúng độc rồI. ")
		end
	else
		Msg2Player("Bạn đưa tay hái một đóa hoa Đại Man Đà La ")
		Msg2Player("Vừa sờ vào hoa, bạn cảm thấy tay mình bị tê liệt, hình như hoa này có độc, bạn liền rút tay lại. ")
	end
end;
