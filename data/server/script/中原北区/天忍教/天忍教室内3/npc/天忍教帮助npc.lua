--天忍教帮助NPC

Include("\\script\\global\\map_helper.lua")
-- T2-sects: cắt Include dragonfive (hệ giáo dục tân thủ) + findnpctask hook sự kiện xuân 2008 (allbrother_0801_*, cần GetLocalDate chưa cài); bỏ option Long Ngũ
npc_name = "Quân sư "
function main(sel)
UTask_tr = GetTask(4)

if (UTask_tr < 10*256) then						--未接天忍教入门任务，未入天忍教
	if (GetFaction() ~= "") then				--如果玩家已经属于另一门派
		Say("Chỉ cần không liên quan đến cơ mật của bổn giáo, có chuyện gì cứ hỏi!", 3, "Tìm hiểu quý giáo/org", "Tìm hiểu các vị cao thủ /member", "Tìm hiểu bố cục nơi này/config")
		return
	else
		Say("Chỉ cần không liên quan đến cơ mật của bổn giáo, có chuyện gì cứ hỏi!", 4, "Tìm hiểu quý giáo/org", "Tìm hiểu các vị cao thủ /member", "Tìm hiểu bố cục nơi này/config", "Làm sao để nhập môn?/task1")
		return	
	end
end;
	
if (UTask_tr == 70*256) then					--天忍教已经出师		
	Say("Không phải ngươi đã xuất sư rồi sao, còn chuyện gì không biết nữa?", 5, "Tiếp tục tìm hiểu Thiên Nhẫn Giáo/org", "Tìm hiểu lại đồng môn trước kia/member", "Tìm hiểu lại bố cục nơi này/config", "Còn nhiệm vụ nào để làm nữa/task3","Tìm hiểu sở trường luyện công/map_help")
	return
end;	

Say("Có chuyện gì cứ hỏi.", 5, "Tìm hiểu bổn giáo/org", "Tìm hiểu đồng môn/member", "Tìm hiểu bố cục nơi này/config", "Tìm hiểu nhiệm vụ /task3","Tìm hiểu sở trường luyện công/map_help")

end;

----------------------------------------------------------------------------------------------

function org()
Say("Muốn biết chuyện gì nữa?", 4, "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;


function member()
Say("Muốn biết về ai?", 10, "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;


function config()
Say("Muốn biết chuyện gì nữa?", 3, "Các vùng lân cận/c1",  "Bố cục bên ngoài/c2", "Bố cục bên trong/c3")
end;


function task1()
Say("Bổn môn chỉ nhận đệ tử thuộc hệ Hỏa, không phân biệt nam nữ. Muốn nhập môn học nghệ, cần phải hoàn thành nhiệm vụ nhập môn.", 1, "Tìm hiểu cụ thể nhiệm vụ nhập môn/v1")
end;


function task2()
Say(" Ngươi đã xuất sư, không cần làm nhiệm vụ của bổn giáo nữa! Hiện đã "..UTask_tr..".", 0)
end;


function task3()

UTask_tr = GetTask(4)

if (UTask_tr > 5*256) and (UTask_tr < 10*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ nhập môn/v1")
end;

if (UTask_tr == 10*256) then
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", giờ đã nhập môn, tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Thất Sát động/v2")
end;

if (UTask_tr > 10*256) and (UTask_tr < 20*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Thất Sát động/v2")
end;

if (UTask_tr == 20*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ đứa bé thông minh/v3")
end;

if (UTask_tr > 20*256) and (UTask_tr < 30*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ đứa bé thông minh/v3")
end;

if (UTask_tr == 30*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", tiếp theo có thể tiến hành:", 1, "nhiệm vụ Bảo Thạch/v4")
end;

if (UTask_tr > 30*256) and (UTask_tr < 40*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "nhiệm vụ Bảo Thạch/v4")
end;

if (UTask_tr == 40*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", tiếp theo có thể tiến hành:", 1, "nhiệm vụ hành thích/v5")
end;

if (UTask_tr > 40*256) and (UTask_tr < 50*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "nhiệm vụ hành thích/v5")
end;

if (UTask_tr == 50*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", tiếp theo có thể tiến hành:", 1, "nhiệm vụ cứu người/v6")
end;

if (UTask_tr > 50*256) and (UTask_tr < 60*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "nhiệm vụ cứu người/v6")
end;

if (UTask_tr == 60*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ xuất sư /v7")
end;

if (UTask_tr > 60*256) and (UTask_tr < 70*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ xuất sư /v7")
end;

if (UTask_tr >= 70*256) and (UTask_tr < 80*256) then	
Say(" Muốn nhập môn học nghệ, trước tiên phải thông qua hoàn thành nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công, được phong Danh hiệu. Sau khi hoàn thành nhiệm vụ xuất sư sẽ thành nghệ xuất sư.Hiện đã "..UTask_tr..", nhiệm vụ đang tiến hành là:", 1, "Trùng phản sư môn/v8")
end;

end;

----------------------------------------------------------------------------------------------

function o1()
Say("Bổn giáo lập nên ở Đại Kim là để đối chọi với Võ lâm Trung Nguyên, được tin tưởng trở thành Quốc Giáo, Giáo chủ Hoàn Nhan Hùng Liệt cũng là quốc sư của Đại Kim.", 4, "Biết rồi/ok", "Vị trí địa lý /o2", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;

function o2()
Say("Đây là tổng đàn của bổn giáo, nằm ở vị trí bí mật dưới thung lũng phía đông Biện Kinh.", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;

function o3()
Say("Bổn giáo có bối cảnh chính trị rất phức tạp. Mục đích là giúp nhà Kim Nam hạ diệt Tống, nhất thống thiên hạ!", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Đặc sắc môn phái/o4")
end;

function o4()
Say("Khác biệt lớn nhất của bổn giáo với các môn phái khác là: bổn giáo thành lập vì mục đích chính trị. Các nhân vật gia nhập bổn giáo không phải để học nghệ, mà vì mục đích chính trị, những người này thường giữ địa vị cao trong bổn giáo. Bổn giáo hành sự nghiêm mật, giáo quy rất nghiêm, đối với những kẻ phản bội sẽ trừng trị không tha.", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Địa vị giang hồ /o3")
end;

--------------------------------

function m1()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>215,195<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter> Kim quốc Quốc sư, nhất đại kiêu hùng, đa mưu túc trí nhưng kiêu căng ngạo mạn.", 10, "Biết rồi/ok", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m2()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>225,199<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter>, văn võ song toàn, phong lưu nho nhã, nửa chính nửa tà ", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m3()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>207,189<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter>, là người gian trá giảo hoạt, bất chấp mọi thủ đoạn để đạt được mục tiêu", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m4()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>213,201<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter>, thất công chúa của Kim quốc, van võ song toàn, thông minh lanh lợi. Gia nhập Thiên Nhẫn Giáo với mục đích giám sát Hoàn Nhan Hùng Liệt!", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m5()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>205,197<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter>, tính tình nóng nảy, háo thắng. Một khi đã hạ thủ thì không vị tình bất cứ ai!", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m6()
Say("Vị trí: <color=blue>Quãng trường<color>   Tọa độ: <color=blue>200,198<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter>, võ nghệ cao cường nhưng hơi đễnh đãng, nhiều lúc khiến đồng môn phải dở khóc dở cười", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m7()
Say("Vị trí: <color=blue>Lối vào mật thất<color>   Tọa độ: <color=blue>207,195<color>   Phụ trách: <color=blue>nhiệm vụ<color><enter>, chỉ là một đệ tử thông thường, chưa có biểu hiện gì xuất sắc", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Tháp Lý Hãn/m8", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m8()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>207,199<color>   Phụ trách: <color=blue>Giao dịch binh khí<color>", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Vũ Địch/m9", "Kỳ Hựu/m10")
end;

function m9()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>208,198<color>   Phụ trách: <color=blue>Giao dịch trang bị<color>", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Kỳ Hựu/m10")
end;

function m10()
Say("Vị trí: <color=blue>Thiên Nhẫn giáo tầng 3<color>   Tọa độ: <color=blue>210,198<color>   Phụ trách: <color=blue>Giao dịch Dược phẩm<color>", 10, "Biết rồi/ok", "Giáo chủ Hoàn Nhan Hùng Liệt/m1", "Tả Hộ pháp Đoan Mộc Duệ /m2", "Hữu Hộ pháp Gia Lục Tỵ Ly/m3", "Phong Đường Đường chủ Hoàn Nhan Tuyết Y/m4", "Hỏa Đường Đường chủ Ngột Ngạo/m5", "Nhật Nguyệt Đàn chủ Ô Hợp Tát/m6", "Thiên Nhẫn Tử Sĩ /m7", "Tháp Lý Hãn/m8", "Vũ Địch/m9")
end;

--------------------------------

function c1()
Say("Bên ngoài đi theo hướng nam sẽ đến Biện Kinh", 3, "Biết rồi/ok", "Bố cục bên ngoài/c2", "Bố cục bên trong/c3")
end;

function c2()
Say("Quảng trường có lối ra vào mật thất", 3, "Biết rồi/ok", "Các vùng lân cận/c1", "Bố cục bên trong/c3")
end;

function c3()
Say("Mật thất gồm 3 tầng. Tầng 1 không có sơn động; tầng 2 có Thất Sát động (190,190) ; tầng 3 có Thánh động (218,192) . Tổng đàn nằm ở tầng 3.", 3, "Biết rồi/ok", "Các vùng lân cận/c1",  "Bố cục bên ngoài/c2")
end;

--------------------------------

function v1()							
Talk(4, "", "Thông qua hoàn thành nhiệm vụ này, ngươi có thể gia nhập Thiên Nhẫn Giáo, trở thành <color=blue>Sát thủ<color>, học được võ công <color=blue>Tàn Dương Như Huyết<color>.<enter>Tiếp nhận nhiệm vụ, cần phải đạt điều kiện sau: Ngũ hành thuộc tính: hệ Hỏa, đắng cấp đạt đến 10, không làm nhiệm vụ nhập môn của bất kỳ môn phái nào","Bước 1: Đến <color=blue>Lối vào mật thất<color> gặp <color=blue>Thiên Nhẫn Tử Sĩ<color>. Tiếp nhận nhiệm vụ, đến <color=blue>Hoa Sơn<color> tìm <color=red>Vũ Vương Kiếm<color>.", "Bước 2: Đến <color=blue>Hoa Sơn<color> đánh bại <color=blue> Đại Hoán Hùng, Đại Dã Trư<color> hoặc <color=blue>Đại Thích Vị<color> sẽ lấy được <color=red>Vũ Vương Kiếm<color>.", "Bước 3: Trở về Thiên Nhẫn Giáo, giao <color=red>Vũ Vương Kiếm<color> cho <color=blue>Thiên Nhẫn Tử Sĩ<color>, nhiệm vụ hoàn thành. Nếu Vũ Vương Kiếm mất đi,cần phải thực hiện nhiệm vụ lại từ đầu!")
end;


function v2()
Talk(4, "", "Sau khi hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Vô ảnh Sát thủ<color>, học được võ công <color=blue>Thiên Nhẫn Đao pháp, Thiên Nhẫn Mâu pháp, Hỏa Liên Phần Hoa<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 10","Bước 1: Đến <color=blue>Thiên Nhẫn giáo tầng 3<color> gặp <color=blue>Hỏa Đường Đường chủ Ngột Ngạo<color>. Tiếp nhận nhiệm vụ, vào <color=blue>Thất Sát động<color> lấy <color=red>3 mảnh lệnh bài<color>.", "Bước 2: Lên tầng 2, vào <color=blue>Thất Sát động<color>, đánh bại <color=blue>7 tên Tử tù<color> sẽ lấy được <color=red>3 mảnh lệnh bài<color>.", "Bước 3: Trở lại <color=blue>tầng 3<color> giao <color=red>lệnh bài<color> cho <color=blue>Hỏa Đường Đường chủ Ngột Ngạo<color>, nhiệm vụ hoàn thành. ")
end;


function v3()
Talk(5, "", "Sau khi hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Tử Sĩ <color>, học được võ công <color=blue>ảo ảnh Phi Hồ<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 20 và đã hoàn thành nhiệm vụ Thất Sát lệnh.","Bước 1: Đến <color=blue>Quãng trường<color> gặp <color=blue>Nhật Nguyệt Đàn chủ Ô Hợp Tát<color>, nhận nhiệm vụ đi trả lời câu hỏi, đi tìm <color=blue>đứa bé trai<color> lấy lại <color=red>Nhật Nguyệt Song Luân<color>", "Bước 2: Đến khu rừng phía Đông tìm <color=blue>đứa bé trai (213,203)<color>, trả lời chính xác câu đố, lại nhận nhiệm vụ đi tìm <color=red>tiểu Hoàng cẩu<color> và <color=red>tiểu Khôi lư<color>", "Bước 3: Đến khu rừng phía Tây tìm thấy <color=red>tiểu Hoàng cẩu (210,191)<color> và <color=red>tiểu Khôi lư (196,195)<color>, giao cho <color=blue>đứa bé trai<color> đổi lấy <color=red>Nhật Nguyệt Song Luân<color>.", "Bước 4: trở về giao <color=red>Nhật Nguyệt Song Luân<color> cho <color=blue>Ô Hợp Tát<color>, nhiệm vụ hoàn thành. Nếu Nhật Nguyệt Song Luân mất đi,cần phải thực hiện nhiệm vụ lại từ đầu!")
end;


function v4()
Talk(5, "", "Sau khi hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>U Minh Tử Sĩ<color>, học được võ công <color=blue>Liệt Hỏa Tình Thiên, Thôi Sơn Điền Hảỉ, Phi Hồng Vô Tích<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 30 và đã hoàn thành nhiệm vụ đứa bé thông minh.","Bước 1: Đến <color=blue>Thiên Nhẫn giáo tầng 3<color> gặp <color=blue>Hỏa Đường Đường chủ Hoàn Nhan Tuyết Y<color>. Tiếp nhận nhiệm vụ, đến <color=blue>Tần Lăng<color>tìm 4 loại bảo thạch: <color=red>Cáp Huyết Hồng, Băng Tinh Lam, Tổ Mẫu Lục, Vân Mộng Tử<color>.", "Bước 2: Đến <color=blue>Tần Lăng<color>, đánh bại <color=blue>Đạo bảo tặc<color>, sẽ lấy được 3 viên: <color=red>Cáp Huyết Hồng; Băng Tinh Lam; Tổ Mẫu Lục<color>.", "Bước 3: Ra phía ngoài Tần Lăng tìm một <color=blue>Nông phu (296,158)<color>, sẽ mua được <color=red>Vân Mộng Tử<color>.", "Bước 4: Trở về <color=blue>Thiên Nhẫn giáo tầng 3<color>, giao 4 loại Bảo thạch cho <color=blue> Hoàn Nhan Tuyết Y<color>, nhiệm vụ hoàn thành. ")
end;


function v5()
Talk(4, "", "Sau khi hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Chưởng Kỳ Sứ<color>, học được võ công <color=blue>Bi Tô Thanh Phong<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 40 và đã hoàn thành nhiệm vụ Bảo Thạch.","Bước 1: Đến <color=blue>tầng 3<color> gặp <color=blue>Hữu Hộ pháp Gia Luật Tỵ Ly<color>. Tiếp nhận nhiệm vụ, đến <color=blue> (Kiếm Các Thục đạo) Tỏa Vân động<color> thích sát gian tế <color=blue>Liệu Kỳ<color>.", "Bước 2: Đến <color=blue>Tỏa Vân động<color> đánh bại <color=blue>Liệu Kỳ<color> lấy được một bức <color=red>Thiên Nhẫn mật thư<color>.", "Bước 3: Trở về <color=blue>tầng 3<color> giao <color=red>Thiên Nhẫn Mật thư<color> cho <color=blue>Gia Luật Tỵ Ly<color>, nhiệm vụ hoàn thành. Nếu Thiên Nhẫn Mật thư mất đi, cần phải thực hiện nhiệm vụ lại từ đầu!")
end;


function v6()
Talk(6, "", "Sau khi hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Hộ Giáo sứ<color>, học được võ công <color=blue>Lịch Ma Đoạt Hồn<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 50 và đã hoàn thành nhiệm vụ hành thích.","Bước 1: Đến <color=blue>tầng 3<color> gặp <color=blue>Tả Hộ pháp Đoan Mộc Duệ<color>. Tiếp nhận nhiệm vụ, đến <color=blue>Biện Kinh Thiết Tháp<color> cứu Phụng Hấp Như.", "Bước 2: Đến <color=blue>tầng 1 Thiết Tháp<color>, đánh bại <color=blue>Đao binh đội trưởng, Thương binh độ trưởng<color> hoặc <color=blue>Cung binh đội trưởng<color> sẽ lấy được <color=red>Chìa khóa<color>, mở <color=blue>Bảo rương ở tầng 1<color>, mở được <color=blue>cơ quan thứ nhất<color>.", "Bước 3: Lên <color=blue>tầng 2 Thiết Tháp<color>, đánh bại <color=blue>Đao binh thống lĩnh<color> hoặc <color=blue>Cung binh thống lĩnh<color> sẽ lấy được <color=red>Chìa khóa<color>,nhấp vào <color=blue>Bảo rương ở tầng 2<color>, mở được <color=blue>Cơ quan thứ 2<color>.", "Bước 4: Lên <color=blue>tầng 3 Thiết Tháp<color>, đánh bại <color=blue>Tổng binh<color> lấy được <color=red>Chìa khóa<color>, nhấp vào <color=blue>Bảo rương ở tầng 3<color>, mở <color=blue>Cơ quan thứ 3<color> cứu được Phụng Hấp Như.", "Bước 5: Trở về <color=blue>Thiên Nhẫn giáo<color>, gặp <color=blue> Đoan Mộc Duệ<color> phục mệnh, nhiệm vụ hoàn thành. ")
end;


function v7()
Talk(10, "", "Sau khi hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Tát Mãn Pháp Vương<color>, thuận lợi xuất sư.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 50 và đã hoàn thành nhiệm vụ cứu người.","Bước 1: Đến <color=blue>tầng 3<color> gặp <color=blue>Giáo chủ Hoàn Nhan Hùng Liệt<color>. Tiếp nhận nhiệm vụ,  đi tìm <color=red>5 thanh Đoạn Kiếm<color>,và đến <color=blue>Thiên Nhẫn Thánh động<color>lấy về <color=red>sách da dê<color>.", "Bước thứ 2:Đến <color=blue>Biện Kinh<color> tìm <color=red>5 thanh Đoạn Kiếm<color>:<enter>thanh thứ 1:đến chỗ thợ rèn gặp <color=blue>Khúc Thiết Tượng?218,190?<color>,tiếp nhận nhiệm vụ,mang <color=red>Ngân Trâm<color> cho Trương quả phụ. Đến phía đông tìm <color=blue>Trương quả phụ?213,199?<color>, giao Ngân Trâm,nhận được <color=red>Hương Nang<color>.Giao Hương Nang về cho Khúc Thiết Tượng,nhận được <color=red>Đoạn kiếm 'Yểm Nhật'<color>.", "Thanh thứ 2: Đến <color=blue>cổng Bắc<color> tìm <color=blue>Tôn Tú tài (229,184)<color>,trả lời đúng câu đố sẽ nhận được thanh <color=red>Đoạn kiếm 'Đoạn Thủy'<color>.", "Thanh thứ 3: Đến <color=blue>Sòng bạc<color> tìm <color=blue>Con bạc (201,194)<color>,mua được <color=red>Đoạn kiếm 'Chuyển Hồn'<color>.", "Thanh thứ 4: Đến <color=blue>phía đông bắc<color> tìm <color=blue>Đông Mai (230,190)<color>, tiếp nhận nhiệm vụ giúp cô ta tìm Tiểu hải. Đến <color=blue>quảng trường<color> tìm thấy <color=blue>Tiểu Hải (220,192)<color>, khuyên nó về nhà. Trở lại gặp Đông Mai, nhận được <color=red>Đoạn kiếm 'Khứ Tà'<color>.", "Thanh thứ 5: Đến <color=blue>Tướng Quốc tự<color> tìm <color=blue>Ăn mày (210,187)<color>, liên tục bố thí 3 lần sẽ nhận được <color=red>Đoạn kiếm 'Diệt Hồn' <color>.", "Bước 3: Trở lại Thiên Nhẫn giáo, vào <color=blue>tầng 1 Thánh động<color>, đánh bại 4 con <color=blue>Độc Xà tinh, Nhện tinh, bò cạp tinh, bò cạp chúa<color>,lần lượt nhận được <color=blue>hẩu quyết 'Thiên Địa Huyền Hoàng'; 'Thần Xá Liệt Trương'; 'Giang Hồ Xã Tắc'; 'Duy nngã giáo vương'<color>, tiếp tục đi lên tầng 2", "Bước 4: lên tầng 2<color=blue>Thánh động<color>, đánh bại <color=blue>Bò cạp chúa<color> sẽ lấy được <color=red>Chìa khóa<color>, nhấp vào <color=blue>Bảo rương (233,197)<color> sẽ lấy được <color=red>sách da dê<color>.", "Bước 5: Giao<color=red>sách da dê<color> về cho <color=blue>Hoàn Nhan Hùng Liệt<color>, nhiệm vụ hoàn thành. Nếu sách da dê mất đi, phải thực hiện nhiệm vụ lại từ đầu!")
end;

function v8()
Talk(3,"","Thông qua Trùng phản sư môn, ngươi được phong là <color=blue>Thánh Giáo Trưởng lão<color>, học được tuyệt học trấn phái <color=blue>Thiên Ma Giải Thể; võ công Thâu Thiên Hoán Nhật; Ma Diệm Thất Sát<color>.","Bước 1: Sau khi đạt đến cấp 60, đến <color=blue>Thiên Nhẫn Giáo tầng 3<color> gặp <color=blue>Giáo chủ<color>, xin được trùng phản Thiên Nhẫn Giáo.","Bước 2: Tặng cho môn phái <color=red>50000 ngân lượng<color> trùng phản Thiên Nhẫn Giáo.")
end;

--------------------------------

function ok()
end;
