--中原北区 汴京府 路人15刘员外对话
--by xiaoyang  (2004\4\12)


function main(sel)
	Uworld127 = GetTask(127)
	Uworld30 = GetByte(GetTask(30),1)
	if (Uworld127 < 10) and (GetLevel() >= 90) and (Uworld30 == 127) and GetRepute and GetReputeLevel and (GetReputeLevel(GetRepute()) >= 5) and (GetFaction() ~="tianren" ) then   --符合任务条件
		Talk (14,"Uworld127_step1","ấy!. ","Lão viên ngoại! Người làm sao vậy? ","Một lời khó nói hết! Ngươi hãy mau chóng rời khỏi đây, nếu không cũng sẽ bị liên lụy ","Rốt cuộc đã xảy ra chuyện gì? Cứ nói ra xem ta có thể giúp gì được không? Tại hạ bất tài, chỉ có chút sức lực thôi ","Các hạ là người trong giang hồ? ","Máu đổ trong giang hồ, đều có phần của ta ","Vậy thì quá tốt rồi! Không biết là ngươi đã từng nghe qua tên Thất công chúa Hoàn Nhan Tuyết Y của Đại Kim chưa? ","Hoàn Nhan công chúa lanh lợi thông minh, dung nhan tuyệt thế, là con gái mà Hoàng Thượng yêu nhất ","Không sai! Con trai của lão phu hiện đang làm công sai trong phủ của công chúa ","Như vậy thì quá tốt rồi? Ông còn gì phải lo buồn? ","Đáng lo là cô công chúa này vốn được cưng chiều quá đáng. Gần đây nghe nói công chúa muốn bắt con đại điêu đã hàng trăm tuổi ở Lưu môn quan sơn, dù nó đã cắn trọng thương nhiều người, đến Khuyển tử cũng vậy. ","Bị trọng thương? Vậy việc điều trị thế nào rồi? ","Lão phu chỉ có một ít gia sản, Khuyển Tử lại bị trọng thương như vầy. Nhưng trong vòng 1 tháng không bắt được con linh điêu đó thì cả nhà sẽ bị chém đầu ","A! nghiêm trọng vậy sao " )
	elseif (Uworld127 == 10) and (HaveItem(374) == 0) then
		AddEventItem(374)
		Msg2Player("Lại nhận được lệnh bài ở phủ công chúa ")
		Talk(1,"","Thấy ngươi cũng tàm tạm, lệnh bài đây lấy đi!")
	elseif (Uworld127 == 100) or (Uworld127 == 110) then                                                             --任务完成
		Talk(4,"U127_finish","Cuối cùng ngươi cũng quay lại!"," Lưu tiên sinh! Chuyện của Lệnh lang không có gì phải lo lắng ","Mặc dù ta đã rất tin tưởng ngươi, nhưng thật sự cũng không tin là ngươi có thể bắt được Linh điêu! Nếu như bắt được, thì đại ân của ngươi đối với Lưu gia, ta dù cho đến chết cũng không thể quên!"," Đừng quá khách sáo! Tại hạ xin cáo từ.")
	elseif (Uworld127 > 10)and (Uworld127 < 100) then                                            --任务进行中
		Talk(1,"","Sinh mạng của cả gia đình ta nằm trong tay ngươi, ngươi nhất định phải thành công!")
	elseif (Uworld127 >= 245) then                                                                 --任务完成后
		Talk(1,"","Mời ân nhân vào nhà ngồi, trên giang hồ sống chết khó lường! Xin hãy bảo trọng thân thể!")
	else    
		Talk(1,"","Ai sống trên đời đều như nhau, chỉ cần vui vẻ sống qua ngày là được.")
	end
end;

function Uworld127_step1()
	if (GetCamp() == 0) and (GetTask(75) < 255) then		-- 白名未学野球拳的，不允许接任务
		Talk(1,"","ầy! Nói ra cũng chỉ làm trò cười cho thiếu hiệp mà thôi")
	else
		Say("Thời hạn đã hết rồi! Bây giờ biết phải làm sao đây!",2,"Hừm! Mọi người không cần lo lắng! Ta đang đợi thử xem cô công chúa hư đốn này lợi hại thế nào?! /U127_get","Thế lực của công chúa rất mạnh, tại hạ sợ không đương nổi /no")  --任务启动
	end
end

function U127_get()
	Talk(3,"","Công chúa là người độc ác háo thắng! Tốt nhất ngươi không nên dính vào","Ông yên tâm! Ta nhất định sẽ bình an trở về!","Tốt lắm! Đây là lệnh bài nhập cung, ta ở đây chờ tin vui của ngươi.")
	AddEventItem(374)
	SetTask(127,10)
	Msg2Player("Tiếp nhận nhiệm vụ: Đi tìm Hoàng Nhan Tuyết Y, để lấy lại sự công bằng cho Lưu viên ngoại ")
	AddNote("Tiếp nhận nhiệm vụ: Đi tìm Hoàng Nhan Tuyết Y, để lấy lại sự công bằng cho Lưu viên ngoại ")
end

function no()
end

function U127_finish()
	if(GetTask(127) == 110) then
      SetTask(127,255)
   else
      SetTask(127,245)				  --获得声望的设置变量245
	end
	   if ReturnRepute and AddRepute then
	   add_repute = ReturnRepute(30,100,4)			-- 声望奖励：最大30点，从100级起每级递减4%
	   AddRepute(add_repute)
	   Msg2Player("Hoàn thành nhiệm vụ, trở về Lưu gia, danh vọng tăng lên "..add_repute.."điểm.")
	   end
	   AddNote("Quay lại chỗ Lưu viên ngoại, hoàn thành nhiệm vụ. ")
end
