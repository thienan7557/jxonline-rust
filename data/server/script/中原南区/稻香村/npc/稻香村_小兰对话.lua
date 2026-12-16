----description: 新手村_小兰
--author: wangzg	
--date: 2003/7/18
--Modify:2003/7/21 wangzg
--update 2003/7/28 yuanlan
--Update: 2003-08-07 Dan_Deng
-- Update: Dan_Deng(2003-09-09) 修改装备属性生成方式


function main(sel) 
  	UTask_world38=GetTask(66)
  	if ((UTask_world38 == 0) and (GetLevel() >= 6)) then		-- 需要6级以上才能做任务
  		Talk(3, "select", "Tiểu cô nương tại so lại khóc lóc thảm thương vậy?", "Gia gia mắc bệnh rồi! Nhưng nhà ta lại không có tiền mua thuốc.", "Muốn mua thuốc gì?")
  	elseif (UTask_world38 == 1) then
		Talk(1,"","Cám ơn huynh! Thuốc của ông nội tôi trước đây là do Chủ dược điếm bốc.")
  	elseif (UTask_world38 == 5) then
  		if (HaveItem(186) == 1) then
  			DelItem(186)
  			Talk(1,"","Thật cảm ơn huynh! Ta có một chiếc nhẫn, xin huynh nhận cho!")
  			SetTask(66,10)
  			i = random(0,3)
  			if (i < 3) then 
  				i = 8 
  			else 
  				i = 9 
  			end
  			if AddRepute then AddRepute(i) end
  			AddNote("Giao Xạ Hương Hổ Cốt Cao cho Tiểu Lan, hoàn thành nhiệm vụ. ")
  			Msg2Player("Giao Xạ Hương Hổ Cốt Cao cho Tiểu Lan, hoàn thành nhiệm vụ. ")
  			if (random(0,3) == 0) then				-- 25%的机率得二级戒指
	  				AddItem(0,3,0,2,random(0,4))
  				Msg2Player("Nhận được nhẫn quả Trám. ")
  			else
  				AddItem(0,3,0,1,random(0,4))
  				Msg2Player("Có đượcHoàng Ngọc Giới chỉ. ")
  			end
  			if AddRepute then Msg2Player("Danh vọng của bạn tăng thêm "..i.."điểm.") end
  		else
  			Say("Bạn không cẩn thận làm mất Xạ Hương Hổ Cốt Cao, nếu muốn hoàn thành nhiệm vụ bạn phải có Xạ Hương Hổ Cốt Cao.", 2, "Ta đi kiếm thêm tiền/find", "Tìm chủ tiệm thuốc làm thuốc mới /redo")
  		end		
	elseif ((UTask_world38 > 1) and (UTask_world38 < 10)) then			-- 任务中的普通对话
		Talk(1,"","Cám ơn huynh! Thuốc của ông nội tôi trước đây là do Chủ dược điếm bốc.")
  	elseif (UTask_world38 >= 10) then			-- 完成任务后的对话
  		Talk(1,"","Cảm ơn huynh! Có thuốc rồi, bệnh của ông nội nhất định sẽ khỏi.")
	else					-- 非任务对话
  		Talk(1,"","Ông nội Gia gia tuổi đã cao, sức khỏe lại không tốt! Ta chỉ hy vọng mình biết y thuật để trị bệnh cho ông.")
	end
end;

function select()
	Say("Ta cũng không biết là thuốc gì, chính là trước đây Chủ dược điếm cho ông ta.", 2, "Giúp làm thuốc /yes", "Không liên quan đến việc của ta /no")
end;

function yes()
	Talk(1,"","Cám ơn huynh! Thuốc của ông nội tôi trước đây là do Chủ dược điếm bốc.")
	SetTask(66,1)
	AddNote("Nhận nhiệm vụ: Giúp Ông Tiểu Lan tìm thuốc. ")
	Msg2Player("Nhận nhiệm vụ: Giúp Ông Tiểu Lan tìm thuốc. ")
end;

function no()
end;

function find()
end;

function redo()
Talk(1,"","Đến dược điếm lấy thuốc!")
SetTask(66, 2)
SetTask(67, 0)
AddNote("<color=red> Bởi vì Xạ Hương Hổ Cốt Cao bị mất, vui lòng đi tìm Ông chủ tiệm thuốc làm lại thuốc. <color> ")
Msg2Player("Bởi vì Xạ Hương Hổ Cốt Cao bị mất, vui lòng đi tìm Ông chủ tiệm thuốc làm lại thuốc. ")
end;
