--西南北区 成都府 衙门差役对话 世界任务（成都杀野猪）
-- Update: Dan_Deng(2004-03-19)

FESTIVAL06_NPCNAME = "<color=yellow>:<color>";

Include("\\script\\global\\repute_head.lua")

Include([[\script\global\路人_衙门卫兵.lua]]);

function main(sel)
    gsoldier_entance();
end;

function main_former()
	Uworld11 = GetTask(11)
	if (Uworld11 == 100) then			-- 任务完成
		W11_prise()
	elseif (Uworld11 < 255) and (Uworld11 >= 1) then		-- 任务中
		Talk(1,"","Muốn lãnh thưởng hả? Giết mười con heo rừng đi rồi hãy nói!")
	elseif (Uworld11 > 255) then		-- 任务已经完成
		Talk(1,"","Gần Thành Đô có rất nhiều núi, thường có heo rừng xuất hiện,lần này may nhờ có ngươi mới có thể bảo đảm được thu hoạch của năm nay.")
	else			-- 未接任务
		Talk(1,"","Ngươi dám xông vào nha môn? Đúng là ăn gan hùm mật gấu!")
	end
end;

function W11_prise()
	Talk(1,"","Đã giết chết 10 con heo rừng? Tốt quá! Ta thay mặt trăm họ Thành Đô đa tạ ngươi và các vị hiệp sĩ đã ra tay. Đây là 500 lượng thưởng!")
	Earn(500)
	SetTask(11,os.date("%Y%m%d"))
	i = random(0,99)
	if (i < 50) then			-- 50%几率
		x = 3
	elseif (i < 85) then		-- 35%几率
		x = 4
	else							-- 15%几率
		x = 5
	end
	if AddRepute then AddRepute(x) end
	Msg2Player("Nhiệm vụ hoàn thành, được thưởng 50 lượng bạc, điểm thanh thế của bạn được tăng "..x.."điểm.")
end;
