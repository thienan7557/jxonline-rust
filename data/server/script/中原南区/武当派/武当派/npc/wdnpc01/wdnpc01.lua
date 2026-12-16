--description: 武当派小道士清风　捡木桶任务（武当入门任务）
--author: yuanlan
--date: 2003/5/14
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-17)
-- Update: Dan_Deng(2004-01-12)重新设计入门任务，改为记名弟子任务

Include("\\script\\global\\repute_head.lua")

function main()
	UTask_wd = GetTask(5)
	UTask_world31 = GetByte(GetTask(31),1)
	if (UTask_world31 == 0)	and (GetLevel() >= 10) and (GetFaction() ~= "武当派") then			-- 水桶任务启动
		Say("Khi ta lấy nước không cẩn thận đã làm đứt dây thùng, kết quả là <color=Red>thùng gỗ<color> rơi xuống <color=Red>giếng<color>, không lấy được nước,quay về nhất định bị sư huynh quở trách. Ngươi có đồng ý giúp ta lấy thùng gỗ lên không?", 2, "Đồng ý!/uworld31_get_yes", "ta không giúp ngươi được /uworld31_get_no")
	elseif (UTask_world31 == 5) and (HaveItem(65) == 1) then					--有木桶
		uworld31_prise()
	elseif (UTask_world31 < 10) then 					--尚未完成捡木桶任务
		Talk(1,"","<color=Red>Thùng gỗ<color> của ta rơi xuống <color=Red>giếng<color>, nếu không tìm được <color=Red>thùng gỗ<color>, không lấy được nước sẽ bị Sư huynh trách phạt.")
	elseif (UTask_world31 == 10) then 					--以前完成捡木桶任务
		UTask_world31 = SetByte(GetTask(31),1,127)
		SetTask(31,UTask_world31)
		Talk(1,"","Cảm ơn ngươi lần trước đã giúp ta lấy lại thùng gỗ! Ta sẽ cho ngươi làm đệ tử ký danh Võ Đang phái, sau này ngươi có thể mua bán trang bị vũ khí của Võ Đang phái.")
	elseif (GetFaction() == "武当派") then   				--已经入门，尚未出师
		Talk(1,"","Hàng ngày đều kêu ta tới đây lấy nước, còn thời gian đâu mà tu luyện nữa! Ngươi có rảnh thì đến nói chuyện với ta được không?")
	elseif (UTask_wd == 70*256) then							--已经出师
		Talk(1,"","Ngươi thật có bản lĩnh! Chao ôi! Bao giờ ta mới có thể xuất sư đây?")
	else
		Talk(1,"","Võ Đang sơn bắc thông với Tần Lĩnh, phía Nam giáp với Ba Sơn, liên miên khởi phục, ngang dọc trăm dặm, 72 đỉnh hùng vĩ lạ kì, hàng năm người ta du ngoạn đến đây rất đông!")
	end
end;

function uworld31_get_yes()
	Talk(1,"","Hay quá! <color=Red>Thùng gỗ<color> bị rơi xuống <color=Red>giếng<color> đó.")
--	DelItem(65)									--防止重接任务后，玩家捡起任务道具
	SetTask(31,SetByte(GetTask(31),1,5))
	AddNote("Gặp tiểu đạo sĩ Thanh Phong ở giếng Ma châm phía Đông trước núi, Tiếp nhận nhiệm vụ: Giúp đỡ Thanh Phong xuống đáy giếng tìm thùng gỗ. ")
	Msg2Player("Tiếp nhận nhiệm vụ: Giúp đỡ Thanh Phong xuống đáy giếng tìm thùng gỗ. ")
end;

function uworld31_get_no()
	Talk(1,"","Vậy ta tìm người khác giúp!")
end;

function uworld31_prise()
	DelItem(65)
	UTask_world31 = SetByte(GetTask(31),1,127)
	i = ReturnRepute(25,24,4)		-- 缺省声望12，最大无损耗等级24级，每级递减8%
	SetTask(31,UTask_world31)
	AddRepute(i)		-- 加声望
	Talk(1,"","Cảm ơn ngươi đã giúp ta lấy lại thùng gỗ! Ta đã đứng ở đây rất lâu, ngươi là trong số ít người chịu giúp ta tìm lại thùng gỗ, ta phong ngươi là đệ tử ký danh Võ Đang phái,sau này ngươi có thể mua bán trang bị vũ khí của Võ Đang phái.")
	AddNote("Giúp đỡ tiểu đạo sĩ Thanh Phong tìm lại thùng gỗ, nhiệm vụ hoàn thành. Trở thành Ký danh đệ tử. Danh vọng tăng thêm ")
	Msg2Player("Giúp đỡ tiểu đạo sĩ Thanh Phong tìm lại thùng gỗ, nhiệm vụ hoàn thành. Trở thành Ký danh đệ tử. Danh vọng tăng thêm "..i.."điểm.")
end

function no()
end;
