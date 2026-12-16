--中原北区 汴京府 路人18陈三宝对话

-- 修改后与邪教主线相关的汴京陈三宝脚本
-- Edited by peres
-- 2005/01/18


function main(sel)

-- 新任务系统与邪教主线相关的脚本 --

local myTaskValue = GetTask(1003)

	if (myTaskValue==330) then -- 玩家拿到了蓝花瓷瓶后回来与陈三宝的对话
		Say("Nếu như ngươi có thể tìm giúp ta bình hoa đó thì xem như ngươi là ân nhân của cả gia tộc ta!",0);
		return
	end

	
-- 新任务系统与邪教主线相关的脚本 --

Say("Toàn là hàng sành sứ hảo hạng đây! Kim cổ đều có! Khách quan! Chjọn 1 cái đi!",0)

end;

